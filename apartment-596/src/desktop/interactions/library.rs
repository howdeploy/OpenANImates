use super::Scene;
use cap_fs_ext::{DirExt, FollowSymlinks, MetadataExt, OpenOptionsFollowExt};
use cap_std::fs::{Dir,OpenOptions};
use std::io::{self,Read};
use std::path::PathBuf;
use std::sync::{Arc,mpsc::{self,Receiver,TryRecvError}};
use std::time::{Duration,Instant};

const KIB:usize=1024;
const BUILTINS:&[u8]=include_bytes!("builtin.json");

fn roots()->Vec<PathBuf> {
    let mut roots=Vec::new();
    if let Some(base)=dirs::data_local_dir() {
        roots.push(base.join("OpenANImates").join("interactions"));
    }
    if let Some(paths)=std::env::var_os("OPENANIMATES_INTERACTION_PATH") {
        for p in std::env::split_paths(&paths).filter(|p|p.is_absolute()).take(16) {
            if !roots.contains(&p) {roots.push(p);}
        }
    }
    roots
}

fn read(dir:&Dir,name:&str,limit:usize,budget:&mut usize)->Result<Vec<u8>,String> {
    let mut opts=OpenOptions::new();
    opts.read(true).follow(FollowSymlinks::No);
    #[cfg(unix)]
    {
        use cap_std::fs::OpenOptionsExt;
        opts.custom_flags(libc::O_NONBLOCK);
    }
    let file=dir.open_with(name,&opts).map_err(|e|e.to_string())?;
    let meta=file.metadata().map_err(|e|e.to_string())?;
    let max=limit.min(*budget);
    if !meta.is_file() || meta.nlink()!=1 || meta.len()>max as u64 {
        return Err("expected a regular file within the package size budget".into());
    }
    let mut bytes=Vec::with_capacity(meta.len() as usize);
    file.take(max as u64+1).read_to_end(&mut bytes).map_err(|e|e.to_string())?;
    *budget=budget.saturating_sub(bytes.len());
    if bytes.len()>max {return Err("file grew beyond size limit".into());}
    Ok(bytes)
}

fn package(dir:&Dir,budget:&mut usize,decoded:&mut usize)->Result<Scene,String> {
    let bytes=read(dir,"scene.json",256*KIB,budget)?;
    let mut scene:Scene=serde_json::from_slice(&bytes).map_err(|e|format!("scene.json: {e}"))?;
    let start=*budget;
    scene.validate(|file,mapping|{
        let animations=dir.open_dir_nofollow("animations").map_err(|e|e.to_string())?;
        let remaining=(8*KIB*KIB).saturating_sub(start-*budget);
        if let Some(map)=mapping {
            let bytes=read(&animations,file,remaining,budget)?;
            super::Motion::from_bundle(bytes,map)
        } else {
            let bytes=read(&animations,file,remaining.min(2*KIB*KIB),budget)?;
            serde_json::from_slice(&bytes).map_err(|e|e.to_string())
        }
    })?;
    for clip in scene.states.values().filter_map(|s|s.clip.as_ref()) {
        *decoded=decoded.checked_sub(clip.retained_size()).ok_or("catalog decoded motion budget reached")?;
    }
    Ok(scene)
}

#[derive(Default)]
struct Catalog {
    entries:Vec<Arc<Scene>>,
    errors:usize,
}

impl Catalog {
    fn insert(&mut self,mut scene:Scene,builtin:bool)->Result<(),String> {
        if self.entries.iter().any(|e|e.id==scene.id) {
            return Err(format!("duplicate id {}",scene.id));
        }
        let allowed=std::env::var("OPENANIMATES_SHARED_INTERACTIONS").unwrap_or_default();
        scene.shared=scene.trigger.is_none() && !scene.adults
            && (builtin || allowed.split(',').any(|s|s.trim()==scene.id));
        self.entries.push(Arc::new(scene));
        Ok(())
    }

    fn error(&mut self,source:impl std::fmt::Display,error:impl std::fmt::Display) {
        self.errors+=1;
        if self.errors<=32 {
            eprintln!("OpenANImates interactions: {source}: {}",error.to_string().escape_debug().take(360).collect::<String>());
        }
    }

    fn load(roots:&[PathBuf])->Self {
        let mut out=Self::default();
        match serde_json::from_slice::<Vec<Scene>>(BUILTINS) {
            Ok(items)=>for mut s in items {
                let key=s.id.clone();
                let result=s.validate(|_,_|Err("embedded clips must be inline".into())).and_then(|_|out.insert(s,true));
                if let Err(e)=result {out.error(key,e);}
            },
            Err(e)=>out.error("builtin.json",e),
        }
        let mut budget=24*KIB*KIB;
        let mut decoded=48*KIB*KIB;
        let mut remaining=256;
        for path in roots {
            let root=match Dir::open_ambient_dir(path,cap_std::ambient_authority()) {
                Ok(root)=>root,
                Err(e) if e.kind()==io::ErrorKind::NotFound=>continue,
                Err(e)=>{out.error(path.display(),e);continue;}
            };
            let entries=match root.entries() {
                Ok(entries)=>entries,
                Err(e)=>{out.error(path.display(),e);continue;}
            };
            let mut names=Vec::new();
            for entry in entries {
                if remaining==0 {out.error(path.display(),"directory scan limit (256 entries)");break;}
                remaining-=1;
                match entry {
                    Ok(e) if e.file_type().is_ok_and(|t|t.is_dir() || t.is_symlink())=>names.push(e.file_name()),
                    Err(e)=>out.error(path.display(),e),
                    _=>{}
                }
            }
            names.sort();
            for name in names {
                if budget==0 || out.entries.len()>=72 {
                    out.error(path.display(),"catalog budget reached");
                    return out;
                }
                let result=root.open_dir_nofollow(&name).map_err(|e|e.to_string())
                    .and_then(|dir|package(&dir,&mut budget,&mut decoded)).and_then(|s|out.insert(s,false));
                if let Err(e)=result {out.error(path.join(name).display(),e);}
            }
        }
        out
    }
}

// Poll metadata off the UI thread in room-dev. A release only reads on
// first use and F5. Active timelines keep their validated Arc<Scene>.
fn stamp(roots:&[PathBuf])->u64 {
    use std::hash::{Hash,Hasher};
    fn walk(dir:&Dir,level:u8,limit:&mut usize,h:&mut impl Hasher) {
        let Ok(entries)=dir.entries() else {return};
        for entry in entries {
            if *limit==0 {break;}
            *limit-=1;
            let Ok(entry)=entry else {continue};
            let name=entry.file_name();
            name.hash(h);
            if let Ok(meta)=dir.symlink_metadata(&name) {
                meta.len().hash(h);
                meta.modified().ok().map(|t|t.into_std()).hash(h);
                if meta.is_dir() && (level==0 || (level==1 && name=="animations")) {
                    if let Ok(child)=dir.open_dir_nofollow(&name) {walk(&child,level+1,limit,h);}
                }
            }
        }
    }
    let mut h=std::collections::hash_map::DefaultHasher::new();
    let mut limit=1024;
    for root in roots {
        if let Ok(dir)=Dir::open_ambient_dir(root,cap_std::ambient_authority()) {
            root.hash(&mut h);
            walk(&dir,0,&mut limit,&mut h);
        }
    }
    h.finish()
}

#[derive(Default)]
pub(in crate::ui) struct Library {
    pub entries:Vec<Arc<Scene>>,
    pending:Option<Receiver<(u64,Option<Catalog>)>>,
    previous:Option<u64>,
    next:Option<Instant>,
    forced:bool,
    requested:bool,
    pub generation:u64,
}

impl Library {
    pub fn refresh(&mut self,force:bool,locked:bool)->Option<(usize,usize)> {
        self.requested|=force;
        if locked {return None;}
        if let Some(rx)=&self.pending {
            match rx.try_recv() {
                Ok((key,update))=>{
                    self.pending=None;
                    let first=self.previous.is_none();
                    self.previous=Some(key);
                    if let Some(catalog)=update {
                        self.entries=catalog.entries;
                        self.generation=self.generation.wrapping_add(1);
                        if !first || self.forced || catalog.errors>0 {
                            return Some((self.entries.len(),catalog.errors));
                        }
                    }
                }
                Err(TryRecvError::Disconnected)=>{
                    self.pending=None;
                    eprintln!("OpenANImates interactions: catalog worker stopped");
                    return Some((self.entries.len(),1));
                }
                Err(TryRecvError::Empty)=>return None,
            }
        }
        let now=Instant::now();
        if !self.requested && self.next.is_some_and(|t|!cfg!(feature="room-dev") || t>now) {return None;}
        let (tx,rx)=mpsc::channel();
        self.forced=std::mem::take(&mut self.requested);
        let old=if self.forced {None} else {self.previous};
        self.next=Some(now+Duration::from_secs(1));
        match std::thread::Builder::new().name("interaction-catalog".into()).spawn(move || {
            let roots=roots();
            let key=if cfg!(feature="room-dev") {stamp(&roots)} else {0};
            let update=(Some(key)!=old).then(||Catalog::load(&roots));
            let _=tx.send((key,update));
        }) {
            Ok(_)=>self.pending=Some(rx),
            Err(e)=>{eprintln!("OpenANImates interactions: {e}");return Some((self.entries.len(),1));}
        }
        None
    }
}
