//! Source selection is independent of the playing queue. Closing the panel
//! leaves the speaker on until the player pauses it or leaves game mode.
mod playback;
mod panel;

use super::{SPEAKER,russian};
use super::super::{backdrop,icons::Icon,theme};
use eframe::egui;
use serde::Deserialize;
use std::{path::PathBuf,sync::mpsc::{self,Receiver,TryRecvError}};
pub(super) use playback::Bus;

#[derive(Clone,Deserialize)]
struct Track {
    title:String,
    artist:String,
    src:String,
    cover:String,
    duration:f64,
    #[serde(skip)]
    local:Option<PathBuf>,
}

#[derive(Deserialize)]
struct Playlist {
    title:String,
    accent:String,
    tracks:Vec<Track>,
}

#[derive(Default,Clone,Copy,PartialEq)]
enum Mode {
    #[default] Order,
    Repeat,
    Shuffle,
}

pub(super) struct Speaker {
    pub visible:bool,
    lists:Vec<Playlist>,
    browse:usize,
    streaming:usize,
    current:Option<(usize,usize)>,
    volume:f32,
    restore_volume:f32,
    mode:Mode,
    status:playback::Status,
    picker:Option<Receiver<Option<PathBuf>>>,
    files:Option<Receiver<Vec<Track>>>,
    art:Option<Receiver<Option<egui::ColorImage>>>,
    texture:Option<egui::TextureHandle>,
    query:String,
    message:Option<String>,
    seeking:Option<f64>,
    start_time:Option<f64>,
    random:u32,
}

impl Default for Speaker {
    fn default()->Self {
        Self { visible:false, lists:Vec::new(), browse:1, streaming:1, current:None,
            volume:0.57, restore_volume:0.57, mode:Mode::Order,status:Default::default(),picker:None,files:None,
            art:None,texture:None,query:String::new(),message:None,seeking:None,start_time:None,
            random:0x9fe0_a035 }
    }
}

fn tr(ru:&'static str,en:&'static str)->&'static str { if russian() { ru } else { en } }

impl Speaker {
    pub fn open(&mut self) {
        if self.lists.is_empty() {
            self.lists.push(Playlist { title:String::new(),accent:"#ffc364".into(),tracks:vec![] });
            let online:Vec<Playlist>=serde_json::from_str(include_str!("kisa.json"))
                .expect("bundled KISA playlist catalog");
            self.lists.extend(online);
        }
        self.visible=true;
        self.start_time=None;
    }

    pub fn leave(&mut self) {
        self.visible=false;
        self.status=Default::default();
        self.current=None;
        self.texture=None;
        self.art=None;
        self.picker=None;
        self.files=None;
        self.seeking=None;
    }

    pub fn playing(&self)->bool { self.status.playing }

    pub fn level(&self)->f32 {
        if self.status.playing { 0.44+0.56*self.status.peak.min(1.) }
        else if self.visible { 0.41 } else { 0. }
    }

    fn select(&mut self,list:usize) {
        self.browse=list;
        if list!=0 { self.streaming=list; }
        self.query.clear();
        self.message=None;
    }

    fn pick(&mut self,ctx:&egui::Context,folder:bool) {
        if self.picker.is_some() || self.files.is_some() { return; }
        self.picker=Some(if folder {
            backdrop::pick_directory_async(ctx.clone(),tr("Папка с музыкой","Music folder"))
        } else {
            backdrop::pick_file_async(ctx.clone(),tr("Выбрать трек","Choose track"),tr("Музыка","Music"),
                "*.mp3 *.m4a *.aac *.flac *.ogg *.oga *.wav *.MP3 *.M4A *.AAC *.FLAC *.OGG *.OGA *.WAV")
        });
    }

    fn add(&mut self,paths:Vec<PathBuf>) {
        if paths.is_empty() { return; }
        self.select(0);
        let (tx,rx)=mpsc::channel();
        self.files=Some(rx);
        std::thread::spawn(move || {
            let mut tracks=Vec::new();
            for path in paths {
                let paths=if path.is_dir() {
                    let mut files=std::fs::read_dir(path).into_iter().flatten().flatten()
                        .take(10000).map(|p|p.path()).collect::<Vec<_>>();
                    files.sort();
                    files
                } else { vec![path] };
                for p in paths {
                    let Some(ext)=p.extension().and_then(|s|s.to_str()) else { continue; };
                    let ext=ext.to_ascii_lowercase();
                    if !matches!(ext.as_str(),"mp3"|"m4a"|"aac"|"flac"|"ogg"|"oga"|"wav") || !p.is_file() { continue; }
                    let name=p.file_stem().unwrap_or_default().to_string_lossy();
                    let (artist,title)=name.split_once(" - ").unwrap_or(("",name.as_ref()));
                    tracks.push(Track { title:title.into(),artist:artist.into(),src:format!("file.{ext}"),
                        local:Some(p),cover:String::new(),duration:0. });
                }
            }
            let _=tx.send(tracks);
        });
    }

    fn play(&mut self,bus:&Bus,list:usize,index:usize) {
        let Some(track)=self.lists[list].tracks.get(index) else { return; };
        self.current=Some((list,index));
        self.message=None;
        self.seeking=None;
        bus.start(track,0.,self.volume,true);
        self.status=bus.status();
        self.texture=None;
        self.art=None;
        if !track.cover.is_empty() {
            let url=track.cover.clone();
            let (tx,rx)=mpsc::channel();
            self.art=Some(rx);
            std::thread::spawn(move || { let _=tx.send(playback::cover(&url).ok()); });
        }
    }

    fn toggle(&mut self,bus:&Bus) {
        if let Some((list,index))=self.current {
            if self.status.error.is_some() || self.status.ended { self.play(bus,list,index); }
            else { bus.toggle(); self.status=bus.status(); }
        } else { self.play(bus,self.browse,0); }
    }

    fn skip(&mut self,bus:&Bus,advance:isize,finished:bool) {
        let Some((list,index))=self.current else { self.play(bus,self.browse,0); return; };
        let n=self.lists[list].tracks.len();
        if n==0 { return; }
        let next=if self.mode==Mode::Repeat && finished { index }
            else if self.mode==Mode::Shuffle && n>1 && advance>0 {
                self.random^=self.random<<13;
                self.random^=self.random>>17;
                self.random^=self.random<<5;
                (index+1+self.random as usize%(n-1))%n
            } else { (index as isize+advance).rem_euclid(n as isize) as usize };
        self.play(bus,list,next);
    }

    pub fn update(&mut self,bus:&Bus) {
        if let Some(picker)=&self.picker {
            match picker.try_recv() {
                Ok(selected)=>{ self.picker=None; if let Some(p)=selected { self.add(vec![p]); } }
                Err(TryRecvError::Disconnected)=>self.picker=None,
                Err(TryRecvError::Empty)=>{}
            }
        }
        if let Some(files)=&self.files {
            match files.try_recv() {
                Ok(tracks)=>{
                    self.files=None;
                    if tracks.is_empty() {
                        self.message=Some(tr("Подходящие треки не найдены","No supported tracks found").into());
                    }
                    let local=&mut self.lists[0].tracks;
                    let mut seen:std::collections::HashSet<_>=local.iter().filter_map(|t|t.local.clone()).collect();
                    local.extend(tracks.into_iter().filter(|t|t.local.as_ref().is_some_and(|p|seen.insert(p.clone()))));
                }
                Err(TryRecvError::Disconnected)=>self.files=None,
                Err(TryRecvError::Empty)=>{}
            }
        }
        if let Some((list,index))=self.current {
            self.status=bus.status();
            if self.status.duration>0. { self.lists[list].tracks[index].duration=self.status.duration; }
            if self.status.ended && self.status.playing { self.skip(bus,1,true); }
        }
    }
}
