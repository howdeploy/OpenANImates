//! Only the development build looks at the source tree. No polling outside Room::show.
use super::{actions, interior, render, russian, settings::Settings, Room};
use std::{
    fs,
    path::{Path, PathBuf},
    thread::{self, JoinHandle},
    time::{Duration, Instant, SystemTime},
};

type Stamp = (SystemTime, u64);
const MODEL: &str = "assets/studio.glb";
const RUG_ART: &str = "assets/bedroom-rug.png";
const ATLASES: [&str;4] = ["assets/studio.png","assets/finishes.png","assets/editions.png","assets/kitchen.png"];

#[derive(Clone, PartialEq)]
struct Snapshot {
    model: Stamp,
    furniture: Option<Stamp>,
    atlases: [Stamp;4],
    rug_art: Option<Stamp>,
    shaders: [Stamp; 2],
    settings: Stamp,
    actions: Vec<(PathBuf, Stamp)>,
}

fn parallel_assets377_preview(root:&Path)->u8{
    #[cfg(all(feature="room-dev",target_os="windows"))]
    {
        use std::os::windows::fs::MetadataExt;
        if std::env::var_os("OPENANI_VISUAL_QA_OUT").is_some()
            || std::env::var_os("OPENANI_QA_NO_ACTIVATE154").is_some()
            || std::env::var_os("OPENANI_QA_PARALLEL_ASSETS355").is_some()
            || std::env::var_os("OPENANIMATES_OPAQUE_ROOM").is_none()
            || std::env::var("OPENANI_PERF_CANDIDATE329").as_deref()!=Ok("1")
            || std::env::var("OPENANI_PERF_STARTUP356").as_deref()!=Ok("1")
            || !std::env::args_os().any(|a|a=="--game-room"){return 0;}
        let mode=match std::env::var("OPENANI_PERF_PARALLEL_ASSETS377").as_deref(){
            Ok("control")=>1,Ok("2")=>2,Ok("3")=>3,_=>return 0,
        };
        let lab=Path::new(r"X:\OfflineQA\Performance280-Lab");
        let real=|p:&Path,dir:bool|fs::symlink_metadata(p).ok()
            .is_some_and(|m|(if dir {m.is_dir()}else{m.is_file()})&&!m.file_type().is_symlink()&&m.file_attributes()&0x400==0);
        let Some(room)=fs::canonicalize(lab.join("Room233")).ok().filter(|_|real(&lab.join("Room233"),true))else{return 0;};
        if fs::canonicalize(root).ok()!=Some(room.clone())
            || std::env::var_os("OPENANIMATES_ROOM_DIR").map(PathBuf::from).and_then(|p|fs::canonicalize(p).ok())!=Some(room){return 0;}
        let Some(exe)=std::env::current_exe().ok()else{return 0;};
        let Some(slot)=exe.parent()else{return 0;};
        if exe.file_name().is_none_or(|n|n!="OpenANImates-dev356.exe")
            || slot.file_name().is_none_or(|n|n!="Preview356")
            || !real(&exe,false)||!real(slot,true){return 0;}
        let direct=lab.join("Preview356");
        if real(&direct,true)&&fs::canonicalize(&direct).ok().is_some_and(|d|fs::canonicalize(slot).ok()==Some(d)){return mode;}
        // Strict fresh owned proof slot, never arbitrary user directories.
        let Some(run)=slot.parent()else{return 0;};
        let Some(parent)=run.parent()else{return 0;};
        let expected=lab.join("Proof");
        let Some(name)=run.file_name().and_then(|n|n.to_str())else{return 0;};
        // Exactly one additional existing proof family, only if static-prewarm is
        // explicitly enabled and existing PASSIVE/noactivate gates remain in force.
        let tag=name.strip_prefix("ParallelAssets377-").or_else(||{
            if std::env::var("OPENANI_PERF_STATIC_PREWARM382").as_deref()==Ok("1")
                && std::env::var("OPENANI_PERF_PREVIEW_PASSIVE359").as_deref()==Ok("1")
                && std::env::var("OPENANI_PERF_PREVIEW_NO_ACTIVATE356").as_deref()==Ok("1")
                && std::env::var_os("OPENANI_PERF_STATIC_PREWARM382_PLAY").is_none(){
                name.strip_prefix("StaticPrewarm382-")
            }else{None}
        }).or_else(|| {
            // A validated private ordinary foreground slot may use the SAME
            // parallel CPU asset path. The exact Room233, no-reparse, path
            // family and adjacent live profile checks above/below remain.
            if render::ordinary478_slot() {name.strip_prefix("Ordinary478-")} else {None}
        });
        let Some(tag)=tag else{return 0;};
        if tag.len()!=32||!tag.bytes().all(|c|c.is_ascii_hexdigit())
            ||!real(run,true)||!real(parent,true)||!real(&expected,true)
            ||!fs::canonicalize(&expected).ok().is_some_and(|p|fs::canonicalize(parent).ok()==Some(p)){return 0;}
        let profile=slot.join("openanimates-profile.json");
        if !real(&profile,false)
            || !fs::canonicalize(&profile).ok().is_some_and(|profile_real|std::env::var_os("OPENANIMATES_PROFILE").map(PathBuf::from).and_then(|p|fs::canonicalize(p).ok())==Some(profile_real)){return 0;}
        mode
    }
    #[cfg(not(all(feature="room-dev",target_os="windows")))]
    {let _=root;0}
}
impl Snapshot {
    fn scan(root: &Path) -> Result<Self, String> {
        let stamp = |path: &Path| {
            root.join(path).metadata().and_then(|m| Ok((m.modified()?, m.len())))
                .map_err(|e| format!("{}: {e}", path.display()))
        };
        let mut actions = Vec::new();
        for entry in fs::read_dir(root.join("actions")).map_err(|e| format!("actions: {e}"))? {
            let item = entry.map_err(|e| e.to_string())?;
            let path = Path::new("actions").join(item.file_name());
            if path.extension().is_some_and(|ext| ext == "json") && item.file_type().map_err(|e| e.to_string())?.is_file() {
                let info = stamp(&path)?;
                actions.push((path, info));
            }
        }
        actions.sort();
        let [studio,finishes,editions,kitchen]=ATLASES.map(|file| stamp(Path::new(file)));
        let rug_art = match root.join(RUG_ART).metadata() {
            Ok(m) => Some((m.modified().map_err(|e| format!("{RUG_ART}: {e}"))?,m.len())),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
            Err(e) => return Err(format!("{RUG_ART}: {e}")),
        };
        Ok(Self {
            rug_art,
            model: stamp(Path::new(MODEL))?, atlases: [studio?,finishes?,editions?,kitchen?],
            furniture:root.join("furniture.json").exists().then(||stamp(Path::new("furniture.json"))).transpose()?,
            shaders: [stamp(Path::new("room.vert"))?, stamp(Path::new("room.frag"))?],
            settings: stamp(Path::new("room.json"))?, actions,
        })
    }

    fn load(&self, root: &Path, old: Option<&Self>) -> Result<Batch, String> {
        let read = |file: &Path| fs::read(root.join(file)).map_err(|e| format!("{}: {e}", file.display()));
        let mut batch = Batch::default();
        if old.is_none_or(|o| o.settings != self.settings) {
            batch.settings = Some(Settings::parse(&read(Path::new("room.json"))?)
                .map_err(|e| format!("room.json: {e}"))?);
        }
        if old.is_none_or(|o| o.actions != self.actions) {
            let mut scripts = Vec::new();
            for (file, _) in &self.actions {
                actions::append(&mut scripts, &read(file)?).map_err(|e| format!("{}: {e}", file.display()))?;
            }
            batch.scripts = Some(scripts);
        }
        if old.is_none_or(|o| o.shaders != self.shaders) {
            let shader = |file: &str| fs::read_to_string(root.join(file)).map_err(|e| format!("{file}: {e}"));
            batch.assets.shaders = Some((shader("room.vert")?, shader("room.frag")?));
        }
        // The existing watcher already owns a background room-loader. Fan
        // out only CPU reads/decodes inside it; commit only a complete Batch.
        let mode355:u8=if std::env::var_os("OPENANI_VISUAL_QA_OUT").is_some()
            && std::env::var_os("OPENANI_QA_NO_ACTIVATE154").is_some(){
            match std::env::var("OPENANI_QA_PARALLEL_ASSETS355").as_deref(){
                Ok("control")=>1,Ok("2")=>2,Ok("3")=>3,_=>0,
            }
        }else{
            let preview=parallel_assets377_preview(root);
            if preview!=0{eprintln!("ASSETS377 private_preview mode={preview}");}
            preview
        };
        let start355=(mode355!=0).then(Instant::now);
        if mode355>=2{
            self.load_geometry355(root,old,&mut batch.assets,usize::from(mode355))?;
            if let Some(start)=start355{
                eprintln!("ASSETS355 finish mode={mode355} cpu_asset_ms={:.3}",start.elapsed().as_secs_f64()*1000.);
            }
            return Ok(batch);
        }
        if mode355==1{eprintln!("ASSETS355 start mode=1 workers=1");}
        if old.is_none_or(|o| o.model != self.model || o.furniture!=self.furniture) {
            let furniture=if self.furniture.is_some() {read(Path::new("furniture.json"))?} else {b"{}".to_vec()};
            batch.assets.scene = Some(interior::Scene::load(&read(Path::new(MODEL))?,&furniture)
                .map_err(|e| format!("{MODEL}: {e}"))?);
        }
        for (i,path) in ATLASES.into_iter().enumerate() {
            if old.is_none_or(|o| o.atlases[i] != self.atlases[i]) {
                batch.assets.atlases[i] = Some(render::Update::texture(&read(Path::new(path))?)
                    .map_err(|e| format!("{path}: {e}"))?);
            }
        }
        if old.is_none(){
            batch.assets.atlases[5]=Some(render::Update::texture(include_bytes!("assets/labels101.png"))?);
            batch.assets.atlases[6]=Some(render::Update::texture(include_bytes!("assets/food107.png"))?);
        }
        if old.is_none_or(|o| o.rug_art != self.rug_art) {
            batch.assets.atlases[4] = Some(if self.rug_art.is_some() {
                render::Update::texture(&read(Path::new(RUG_ART))?).map_err(|e| format!("{RUG_ART}: {e}"))?
            } else {
                // A 1 px sentinel retires the old rug when switching to a legacy scene.
                render::AtlasPixels::Rgba(image::RgbaImage::new(1,1))
            });
        }
        if let Some(start)=start355{
            eprintln!("ASSETS355 finish mode={mode355} cpu_asset_ms={:.3}",start.elapsed().as_secs_f64()*1000.);
        }
        Ok(batch)
    }

    fn load_geometry355(&self,root:&Path,old:Option<&Self>,assets:&mut render::Update,limit:usize)->Result<(),String>{
        enum Job{Scene,Disk(usize,&'static str),Embedded(usize,&'static [u8]),MissingRug}
        enum Asset{Scene(interior::Scene),Texture(usize,render::AtlasPixels)}
        let read=|path:&Path|fs::read(root.join(path)).map_err(|e|format!("{}: {e}",path.display()));
        let mut jobs=Vec::with_capacity(8);
        if old.is_none_or(|o|o.model!=self.model || o.furniture!=self.furniture){jobs.push(Job::Scene);}
        for (i,path) in ATLASES.into_iter().enumerate(){
            if old.is_none_or(|o|o.atlases[i]!=self.atlases[i]){jobs.push(Job::Disk(i,path));}
        }
        if old.is_none(){
            jobs.push(Job::Embedded(5,include_bytes!("assets/labels101.png")));
            jobs.push(Job::Embedded(6,include_bytes!("assets/food107.png")));
        }
        if old.is_none_or(|o|o.rug_art!=self.rug_art){
            jobs.push(if self.rug_art.is_some(){Job::Disk(4,RUG_ART)}else{Job::MissingRug});
        }
        let run=|job:&Job|->Result<Asset,String>{
            match *job{
                Job::Scene=>{
                    let furniture=if self.furniture.is_some(){read(Path::new("furniture.json"))?}else{b"{}".to_vec()};
                    interior::Scene::load(&read(Path::new(MODEL))?,&furniture)
                        .map(Asset::Scene).map_err(|e|format!("{MODEL}: {e}"))
                }
                Job::Disk(i,path)=>render::Update::texture(&read(Path::new(path))?)
                    .map(|img|Asset::Texture(i,img)).map_err(|e|format!("{path}: {e}")),
                Job::Embedded(i,data)=>render::Update::texture(data).map(|img|Asset::Texture(i,img)),
                Job::MissingRug=>Ok(Asset::Texture(4,render::AtlasPixels::Rgba(image::RgbaImage::new(1,1)))),
            }
        };
        let usable=thread::available_parallelism().map_or(1,|n|n.get());
        let workers=limit.min(usable).min(jobs.len());
        eprintln!("ASSETS355 start mode={limit} workers={workers} jobs={}",jobs.len());
        let next=std::sync::atomic::AtomicUsize::new(0);
        let drain=|| {
            let mut done=Vec::new();
            loop{
                let i=next.fetch_add(1,std::sync::atomic::Ordering::Relaxed);
                let Some(job)=jobs.get(i)else{break};
                done.push((i,run(job)));
            }
            done
        };
        let mut done=thread::scope(|scope|{
            let mut handles=Vec::new();
            for i in 1..workers{
                // A thread-allocation failure simply leaves the jobs to the
                // watcher and any already-created workers.
                match thread::Builder::new().name(format!("room-assets355-{i}")).spawn_scoped(scope,&drain){
                    Ok(h)=>handles.push(h),
                    Err(e)=>{eprintln!("ASSETS355 worker fallback: {e}");break;}
                }
            }
            let mut done=drain();
            for handle in handles{
                done.extend(handle.join().map_err(|_|"Room asset decoder panicked".to_owned())?);
            }
            Ok::<_,String>(done)
        })?;
        done.sort_unstable_by_key(|(i,_)|*i);
        if done.len()!=jobs.len(){return Err("Room asset decoder lost an indexed job".into());}
        // Preserve serialized error precedence and original atlas indices.
        // These are local to the not-yet-published batch.
        for (_,result) in done{
            match result?{
                Asset::Scene(scene)=>assets.scene=Some(scene),
                Asset::Texture(i,img)=>assets.atlases[i]=Some(img),
            }
        }
        Ok(())
    }
}

#[derive(Default)]
struct Batch {
    settings: Option<Settings>,
    scripts: Option<Vec<actions::Script>>,
    assets: render::Update,
}

pub(super) struct Watcher {
    root: PathBuf,
    next_scan: Instant,
    observed: Option<Snapshot>,
    attempted: Option<Snapshot>,
    applied: Option<Snapshot>,
    loading: Option<JoinHandle<Result<Batch, String>>>,
    force: bool,
    error: Option<String>,
}

impl Default for Watcher {
    fn default() -> Self {
        let root = std::env::var_os("OPENANIMATES_ROOM_DIR").map(PathBuf::from)
            .unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("src/desktop/game"));
        Self { root, next_scan: Instant::now(), observed: None, attempted: None, applied: None,
            loading: None, force: false, error: None }
    }
}

impl Watcher {
    pub(super) fn startup356_enabled()->bool{
        cfg!(target_os="windows") && std::env::var_os("OPENANIMATES_OPAQUE_ROOM").is_some()
            && std::env::var("OPENANI_PERF_CANDIDATE329").as_deref()==Ok("1")
            && std::env::var("OPENANI_PERF_STARTUP356").as_deref()==Ok("1")
    }
    pub(super) fn startup356_status(&self)->Option<bool>{
        (Self::startup356_enabled() && self.applied.is_none()).then_some(self.error.is_some())
    }
    fn poll(&mut self, force: bool) -> Result<Option<Batch>, String> {
        self.force |= force;
        if let Some(worker) = &self.loading {
            if !worker.is_finished() { return Ok(None); }
        } else if !self.force && Instant::now() < self.next_scan {
            return Ok(None);
        }
        self.next_scan = Instant::now() + Duration::from_millis(250);
        let done = self.loading.take();
        let force = std::mem::take(&mut self.force);
        let current = {
            let _slow0=super::super::frame::slow376::span(0);
            Snapshot::scan(&self.root)
        }.map_err(|error| {
            // A replace-by-rename can briefly remove a watched path while a load finishes.
            self.attempted = None;
            error
        })?;
        // Ignore partial saves and superseded results, including edits made while decoding a GLB.
        if !force && self.observed.as_ref() == Some(&current) {
            if let Some(worker) = done {
                return worker.join().map_err(|_| "Room asset decoder panicked".to_owned())?.map(Some);
            }
            if self.attempted.as_ref() == Some(&current) { return Ok(None); }
        } else {
            let first = self.observed.is_none();
            self.observed = Some(current.clone());
            self.attempted = None;
            if !first && !force { return Ok(None); }
        }
        let root = self.root.clone();
        let previous = if force { None } else { self.applied.clone() };
        self.attempted = Some(current.clone());
        self.loading = Some(thread::Builder::new().name("room-loader".into())
            .spawn(move || {
                let begin=Instant::now();
                let mut batch=current.load(&root,previous.as_ref())?;
                if Self::startup356_enabled(){
                    batch.assets.prepare_startup356();
                    eprintln!("STARTUP356 cpu_batch_ready ms={:.3}",begin.elapsed().as_secs_f64()*1000.);
                }
                Ok(batch)
            }).map_err(|e| e.to_string())?);
        Ok(None)
    }
}

impl Room {
    pub(super) fn reload_room(&mut self, frame: &eframe::Frame, force: bool) {
        let result = self.reload.poll(force).and_then(|batch| {
            let Some(batch) = batch else { return Ok(()) };
            let assets = batch.assets;
            if assets.shaders.is_some() || assets.atlases.iter().any(Option::is_some) || assets.scene.is_some() {
                let begin=Instant::now();
                if Watcher::startup356_enabled(){eprintln!("STARTUP356 gl_install_begin");}
                self.renderer.install(frame.gl().ok_or("missing OpenGL context")?, assets)?;
                if Watcher::startup356_enabled(){
                    eprintln!("STARTUP356 gl_install_done ms={:.3}",begin.elapsed().as_secs_f64()*1000.);
                }
            }
            if let Some(settings) = batch.settings { self.settings = settings; }
            if let Some(scripts) = batch.scripts {
                self.scripts = scripts;
                self.wheel = None;
            }
            let notify = self.reload.applied.is_some() || self.reload.error.is_some();
            self.reload.applied = self.reload.attempted.clone();
            self.reload.error = None;
            if notify {
                self.notice(if russian() { "Комната обновлена" } else { "Room reloaded" }.into());
            }
            Ok(())
        });
        if let Err(e) = result {
            if self.reload.error.as_ref() != Some(&e) || force {
                eprintln!("Room reload ({}): {e}", self.reload.root.display());
                let message: String = e.lines().next().unwrap_or(&e).chars().take(100).collect();
                let prefix = if russian() { "Ошибка обновления" } else { "Reload failed" };
                self.notice(format!("{prefix} · {message}"));
                self.reload.error = Some(e);
            }
        }
    }
}

#[cfg(test)]
#[test]
#[ignore="exact live room, CPU only; compare parallel asset decode 1/2/3"]
fn parallel_assets377_native(){
    use std::{io::Read, time::Instant};
    use sha2::{Digest,Sha256};
    use super::Vec3;
    assert!(std::thread::available_parallelism().unwrap().get()>=3,"need three actual workers");
    assert!(std::env::var_os("OPENANI_VISUAL_QA_OUT").is_none()&&std::env::var_os("OPENANI_QA_PARALLEL_ASSETS355").is_none()&&std::env::var_os("OPENANI_PERF_PARALLEL_ASSETS377").is_none(),"native proof expects stock env");
    let dir=Path::new(env!("CARGO_MANIFEST_DIR")).join("src/desktop/game"); let root=dir.as_path();
    let files=[
        ("assets/studio.glb","F2C27047F916E16A8C1FDC063D5D0D28DE763F29B2245F17979194F50C340BBD"),
        ("furniture.json","E3566B3A06430868D71E9287DFD6C6C520A3DA027AABEA01951D407EE131DC2F"),
        ("room.vert","F1D828293BAD04EFE80E83E0953126A64A5CEE555C8BA4F93EF2C5D96706629F"),
        ("room.frag","2D5238FA733C615B2CDB2BC162D110AFF459E140D380FC01D76DE99A0A2C39C5"),
        ("assets/studio.png","BDB3DE832A71FAEE460E279FE45A9821E6063D53D274C099F1A8F178832BF2EC"),
        ("assets/finishes.png","46D3B5DD5392C1D2AA9870B4BB52DF83EE8EC2C7BCF15CB9AAE87D1AE974D8BB"),
        ("assets/editions.png","A7DCD879207E593EC20CC78D5C21BB0A2FE3C5F1197771D3F37B1A6455884D6E"),
        ("assets/kitchen.png","3E7CDB1A8A070B0EDF69A05385187BD77D4EB55EB805EF84BDCA9DF87CAD4ED0"),
        ("assets/bedroom-rug.png","6323FF4A8093FEA29DB88122946C85E99D0A5392306DD16B0217E813079329B4"),
    ];
    let verify_inputs=||{
        let mut buf=vec![0u8;1024*1024];
        for (rel,expected) in files {
            let mut f=fs::File::open(root.join(rel)).unwrap();let mut h=Sha256::new();
            loop{let n=f.read(&mut buf).unwrap();if n==0{break;}h.update(&buf[..n]);}
            assert_eq!(format!("{:X}",h.finalize()),expected,"{rel}");
        }
        assert_eq!(format!("{:X}",Sha256::digest(include_bytes!("assets/labels101.png"))),"3133404421477E381965EDD00B4830A6A35950A015A31D59B7582F2BAB77F175");
        assert_eq!(format!("{:X}",Sha256::digest(include_bytes!("assets/food107.png"))),"10567CFAF5A1CB51AFAAD380765072743F74D9196C9CD5803959FA4585B2C7B2");
    };
    verify_inputs();
    let snap=Snapshot::scan(root).unwrap();
    let serial=snap.load(root,None).unwrap().assets;
    let base=serial.scene.as_ref().expect("actual stock scene");
    assert_eq!((base.vertices.len(),base.indices.len(),base.sections.len()),(2460392,8655615,228));
    fn v3(v:Vec3)->[u32;3]{v.to_array().map(f32::to_bits)}
    fn bounds(v:Option<(Vec3,Vec3)>)->Option<([u32;3],[u32;3])>{v.map(|(a,b)|(v3(a),v3(b)))}
    // Exact section and scene witness, all current fields.
    let proof=|a:&interior::Scene,b:&interior::Scene|{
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
            assert_eq!(x.main_slices269.len(),y.main_slices269.len());assert_eq!(x.wardrobe_slices273.len(),y.wardrobe_slices273.len());
            assert!(x.main_slices269.iter().zip(&y.main_slices269).all(|(a,b)|a.0==b.0&&bounds(a.1)==bounds(b.1)));
            assert!(x.wardrobe_slices273.iter().zip(&y.wardrobe_slices273).all(|(a,b)|a.0==b.0&&v3(a.1)==v3(b.1)&&v3(a.2)==v3(b.2)));
            assert_eq!(x.wardrobe_primitives362.len(),y.wardrobe_primitives362.len());
            assert!(x.wardrobe_primitives362.iter().zip(&y.wardrobe_primitives362).all(|(a,b)|a.0==b.0&&v3(a.1)==v3(b.1)&&v3(a.2)==v3(b.2)));
        }
    };
    let check=|candidate:&render::Update|{
        proof(base,candidate.scene.as_ref().expect("candidate scene"));
        for (a,b) in serial.atlases.iter().zip(&candidate.atlases) {
            let render::AtlasPixels::Rgba(a)=a.as_ref().expect("stock atlas") else{panic!("native parallel proof must not activate RGB atlas QA");}; let render::AtlasPixels::Rgba(b)=b.as_ref().expect("candidate atlas") else{panic!("native parallel proof must not activate RGB atlas QA");};
            assert_eq!(a.dimensions(),b.dimensions());assert_eq!(a.as_raw(),b.as_raw());
        }
    };
    let mut timings:[Vec<f64>;3]=std::array::from_fn(|_|Vec::with_capacity(3));
    // Balanced rotated order. Time identical geometry loader only; validate all bytes outside timer.
    for i in 0..3 {
        for offset in 0..3 {
            let mode=1+(i+offset)%3;let mut result=render::Update::default();
            let start=Instant::now();
            snap.load_geometry355(root,None,&mut result,mode).unwrap();
            let ms=start.elapsed().as_secs_f64()*1000.;
            check(&result);timings[mode-1].push(ms);
        }
    }
    verify_inputs();assert!(snap==Snapshot::scan(root).unwrap());
    for (i,ts) in timings.iter_mut().enumerate(){
        ts.sort_by(f64::total_cmp);
        eprintln!("ASSETS377_NATIVE workers={} exact_scene=1 exact_atlases=7 runs=3 min_ms={:.3} median_ms={:.3} max_ms={:.3}",i+1,ts[0],ts[1],ts[2]);
    }
}
