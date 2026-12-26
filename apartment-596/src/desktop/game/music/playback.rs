//! Dedicated decoder for the room speaker. CPAL only reads the short stereo
//! queue. Files, MP4 index seeks, network requests and codec work stay off it.
use super::{Track, SPEAKER};
#[path = "spatial.rs"]
mod spatial;
use glam::Vec3;
use reqwest::{Client, header, StatusCode};
use std::{
    collections::VecDeque,
    fs::File,
    io::{self, Read, Seek, SeekFrom},
    sync::{Arc, Condvar, Mutex, atomic::{AtomicBool,AtomicU64,Ordering}},
    time::Duration,
};
use symphonia::core::{
    errors::Error, formats::{TrackType,SeekMode,SeekTo,probe::Hint},
    io::{MediaSource,MediaSourceStream}, units::Time,
};

const SITE:&str="https://music.deploychan.webcam";
const BLOCK:u64=256*1024;
type Result<T>=std::result::Result<T,Box<dyn std::error::Error + Send + Sync>>;

pub(super) fn http()->Result<(tokio::runtime::Runtime,Client)> {
    let rt=tokio::runtime::Builder::new_current_thread().enable_all().build()?;
    let client=Client::builder().connect_timeout(Duration::from_secs(5))
        .timeout(Duration::from_secs(15)).redirect(reqwest::redirect::Policy::none()).build()?;
    Ok((rt,client))
}

pub(super) fn cover(path:&str)->Result<eframe::egui::ColorImage> {
    if !path.starts_with("/covers/") { return Err("invalid cover path".into()); }
    let (rt,client)=http()?;
    let data=rt.block_on(async {
        let mut r=client.get(format!("{SITE}{path}")).send().await?.error_for_status()?;
        let mut data=Vec::new();
        while let Some(bytes)=r.chunk().await? {
            if data.len()+bytes.len()>4*1024*1024 { return Err("cover too large".into()); }
            data.extend_from_slice(&bytes);
        }
        Result::Ok(data)
    })?;
    let mut reader=image::ImageReader::new(io::Cursor::new(data)).with_guessed_format()?;
    let mut limits=image::Limits::default();
    limits.max_image_width=Some(3072);
    limits.max_image_height=Some(3072);
    reader.limits(limits);
    let picture=reader.decode()?.thumbnail(320,320).to_rgba8();
    Ok(eframe::egui::ColorImage::from_rgba_unmultiplied(
        [picture.width() as usize,picture.height() as usize],picture.as_raw()))
}

// A bounded, seekable HTTP reader. An M4A may put its 'moov' box after the
// media data. Retain the first page when probing the tail of such a file.
struct Remote {
    rt:tokio::runtime::Runtime,
    client:Client,
    url:String,
    length:u64,
    pos:u64,
    page:u64,
    data:Vec<u8>,
    first:Vec<u8>,
    epoch:Arc<AtomicU64>,
    id:u64,
}

impl Remote {
    fn open(track:&Track,epoch:Arc<AtomicU64>,id:u64)->Result<Self> {
        if !track.src.starts_with("/audio/") { return Err("invalid track path".into()); }
        let (rt,client)=http()?;
        let mut source=Self { rt,client,url:format!("{SITE}{}",track.src),length:u64::MAX,
            pos:0,page:0,data:Vec::new(),first:Vec::new(),epoch,id };
        source.fetch(0)?;
        source.first=std::mem::take(&mut source.data);
        Ok(source)
    }

    fn fetch(&mut self, offset:u64)->Result<()> {
        if self.epoch.load(Ordering::Acquire)!=self.id { return Err("cancelled".into()); }
        let end=offset.saturating_add(BLOCK-1).min(self.length-1);
        let req=self.client.get(&self.url).header(header::RANGE,format!("bytes={offset}-{end}"));
        let (len,bytes)=self.rt.block_on(async {
            let mut r=req.send().await?.error_for_status()?;
            if r.status()!=StatusCode::PARTIAL_CONTENT { return Err("server did not send a byte range".into()); }
            let range=r.headers().get(header::CONTENT_RANGE).ok_or("missing range")?.to_str()?;
            let (part,total)=range.split_once('/').ok_or("invalid range")?;
            let total=total.parse::<u64>()?;
            if total==0 || offset>=total || part!=format!("bytes {offset}-{}",end.min(total-1)) {
                return Err("incorrect audio range".into());
            }
            let mut data=Vec::with_capacity(BLOCK as usize);
            while let Some(chunk)=r.chunk().await? {
                if data.len()+chunk.len()>BLOCK as usize { return Err("oversized range".into()); }
                data.extend_from_slice(&chunk);
            }
            if data.len() as u64!=(total-offset).min(BLOCK) { return Err("truncated range".into()); }
            Result::Ok((total,data))
        })?;
        self.length=len;
        self.data=bytes;
        self.page=offset;
        Ok(())
    }
}

impl Read for Remote {
    fn read(&mut self,out:&mut [u8])->io::Result<usize> {
        if self.pos>=self.length || out.is_empty() { return Ok(0); }
        let page=self.pos/BLOCK*BLOCK;
        if page>0 && self.page!=page { self.fetch(page).map_err(io::Error::other)?; }
        let data=if page==0 { &self.first } else { &self.data };
        let src=&data[(self.pos-page) as usize..];
        let count=src.len().min(out.len());
        out[..count].copy_from_slice(&src[..count]);
        self.pos+=count as u64;
        Ok(count)
    }
}

impl Seek for Remote {
    fn seek(&mut self,to:SeekFrom)->io::Result<u64> {
        self.pos=match to {
            SeekFrom::Start(n)=>Some(n),
            SeekFrom::Current(n)=>self.pos.checked_add_signed(n),
            SeekFrom::End(n)=>self.length.checked_add_signed(n),
        }.ok_or_else(||io::Error::other("negative audio offset"))?;
        Ok(self.pos)
    }
}

impl MediaSource for Remote {
    fn is_seekable(&self)->bool { true }
    fn byte_len(&self)->Option<u64> { Some(self.length) }
}

#[derive(Default)]
struct Queue {
    frames:VecDeque<[f32;2]>,
    pending:Option<(Track,f64)>,
    running:bool,
    rate:u32,
    volume:f32,
    cursor:f64,
    position:f64,
    duration:f64,
    done:bool,
    error:Option<String>,
    gain:f32,
    pan_smooth:f32,
    filter:spatial::Filter,
    peak:f32,
}

#[derive(Default)]
struct Shared {
    queue: Mutex<Queue>,
    wake: Condvar,
    epoch: Arc<AtomicU64>,
    playing:AtomicBool,
    unavailable:AtomicBool,
}

#[derive(Default,Clone)]
pub(crate) struct Bus(Arc<Shared>);

#[derive(Default)]
pub(super) struct Status {
    pub position:f64,
    pub duration:f64,
    pub playing:bool,
    pub loading:bool,
    pub ended:bool,
    pub error:Option<String>,
    pub peak:f32,
}

impl Bus {
    pub(crate) fn audible(&self)->bool { self.0.playing.load(Ordering::Relaxed) }

    pub(crate) fn output_lost(&self) {
        self.0.unavailable.store(true,Ordering::Release);
        self.0.playing.store(false,Ordering::Release);
        self.0.epoch.fetch_add(1,Ordering::AcqRel);
        self.0.wake.notify_all();
    }

    pub(super) fn start(&self,track:&Track,from:f64,volume:f32,playing:bool) {
        if self.0.unavailable.load(Ordering::Acquire) { return; }
        let mut q=self.0.queue.lock().unwrap();
        self.0.epoch.fetch_add(1,Ordering::AcqRel);
        q.pending=Some((track.clone(),from));
        q.frames.clear();
        q.done=false;
        q.error=None;
        q.rate=0;
        q.duration=track.duration;
        q.position=from;
        q.cursor=0.;
        q.peak=0.;
        q.volume=volume;
        q.gain=0.;
        q.pan_smooth=0.;
        q.filter=Default::default();
        self.0.playing.store(playing,Ordering::Release);
        self.0.wake.notify_all();
        if q.running { return; }
        q.running=true;
        let bus=self.clone();
        if let Err(e)=std::thread::Builder::new().name("room-music".into()).spawn(move||bus.run()) {
            q.running=false;
            q.error=Some(e.to_string());
            self.0.playing.store(false,Ordering::Release);
        }
    }

    pub(crate) fn stop(&self) {
        let mut q=self.0.queue.lock().unwrap();
        self.0.epoch.fetch_add(1,Ordering::AcqRel);
        self.0.playing.store(false,Ordering::Release);
        q.pending=None;
        q.frames.clear();
        q.done=false;
        q.error=None;
        self.0.wake.notify_all();
    }

    pub(super) fn toggle(&self) {
        self.0.playing.fetch_xor(true,Ordering::AcqRel);
        self.0.wake.notify_all();
    }

    pub(super) fn volume(&self,v:f32) { self.0.queue.lock().unwrap().volume=v; }

    pub(super) fn status(&self)->Status {
        if self.0.unavailable.load(Ordering::Acquire) {
            return Status { error:Some(super::tr("Нет устройства вывода звука","Audio output unavailable").into()),
                            ..Default::default() };
        }
        let q=self.0.queue.lock().unwrap();
        let drained=q.frames.len()<2;
        Status { playing:self.audible(), position:q.position, duration:q.duration,
            loading:self.audible() && drained && !q.done && q.error.is_none(),
            ended:q.done && drained && q.error.is_none(), error:q.error.clone(), peak:q.peak }
    }

    fn run(&self) {
        loop {
            let (id,track,from)={
                let mut q=self.0.queue.lock().unwrap();
                let Some((track,from))=q.pending.take() else { q.running=false; return; };
                (self.0.epoch.load(Ordering::Acquire),track,from)
            };
            let result=self.decode(id,&track,from);
            let mut q=self.0.queue.lock().unwrap();
            if self.0.epoch.load(Ordering::Acquire)==id {
                q.done=true;
                if let Err(e)=result {
                    self.0.playing.store(false,Ordering::Release);
                    q.error=Some(e.to_string());
                }
            }
        }
    }

    fn decode(&self,id:u64,track:&Track,from:f64)->Result<()> {
        let source:Box<dyn MediaSource>=if let Some(path)=&track.local {
            Box::new(File::open(path)?)
        } else { Box::new(Remote::open(track,self.0.epoch.clone(),id)?) };
        let mut hint=Hint::new();
        if let Some((_,ext))=track.src.rsplit_once('.') { hint.with_extension(ext); }
        let stream=MediaSourceStream::new(source,Default::default());
        let mut reader=symphonia::default::get_probe().probe(&hint,stream,Default::default(),Default::default())?;
        let audio=reader.default_track(TrackType::Audio).ok_or("no audio track")?;
        let params=audio.codec_params.as_ref().and_then(|p| p.audio()).ok_or("no codec")?;
        let mut decoder=symphonia::default::get_codecs().make_audio_decoder(params,&Default::default())?;
        let track_id=audio.id;
        let base=audio.time_base;
        let duration=audio.duration.and_then(|d| base?.calc_duration(d)).map(|d|d.as_secs_f64());
        let mut actual=from;
        if from>0. {
            let seek=reader.seek(SeekMode::Coarse, SeekTo::Time {
                time:Time::from_millis((from*1000.) as i64),track_id:Some(track_id)
            })?;
            decoder.reset();
            actual=base.and_then(|b|b.calc_time(seek.actual_ts)).map_or(from,|t|t.as_secs_f64().max(0.));
        }
        let mut samples=Vec::new();
        let mut started=false;
        while self.0.epoch.load(Ordering::Acquire)==id {
            let Some(packet)=reader.next_packet()? else { break; };
            if packet.track_id!=track_id { continue; }
            let decoded=match decoder.decode(&packet) {
                Ok(data)=>data,
                Err(Error::DecodeError(_))=>continue,
                Err(e)=>return Err(e.into()),
            };
            let channels=decoded.spec().channels().count();
            let rate=decoded.spec().rate();
            if channels==0 || !(8000..=384000).contains(&rate) { return Err("invalid audio format".into()); }
            samples.resize(decoded.samples_interleaved(),0f32);
            decoded.copy_to_slice_interleaved(&mut samples);
            if samples.is_empty() { continue; }
            let mut q=self.0.queue.lock().unwrap();
            while q.frames.len()>=2*rate as usize && self.0.epoch.load(Ordering::Acquire)==id {
                q=self.0.wake.wait(q).unwrap();
            }
            if self.0.epoch.load(Ordering::Acquire)!=id { return Ok(()); }
            if !started {
                q.position=actual;
                q.rate=rate;
                if let Some(d)=duration.filter(|d| d.is_finite() && *d>0.) { q.duration=d; }
                q.frames.reserve(2*rate as usize+8192);
                started=true;
            }
            q.frames.extend(samples.chunks_exact(channels).map(|p| [p[0],p[1.min(channels-1)]]));
        }
        if !started { return Err("no decodable frames".into()); }
        Ok(())
    }

    // One point source with a little stereo width. Never wait on the decoder
    // or allocate in the audio device callback.
    pub(crate) fn mix(&self,output:&mut [[f32;2]],rate:u32,eye:Vec3,right:Vec3,doors:[f32;2]) {
        if !self.audible() { return; }
        let Ok(mut q)=self.0.queue.try_lock() else { return; };
        if q.frames.len()<2 || q.rate==0 { return; }
        let route=spatial::route(eye.to_array(),SPEAKER.to_array(),doors);
        let d=Vec3::from_array(route.pan_at)-eye;
        let pan=d.normalize_or_zero().dot(right).clamp(-1.,1.);
        let target=q.volume.powf(1.45)*route.gain;
        let alpha=spatial::smoothing(720.,rate);
        let follow=spatial::smoothing(9.,rate);

        let final_pan=q.pan_smooth+(pan-q.pan_smooth)*(1.-(1.-follow).powi(output.len() as i32));
        let start_gain=[(0.5-0.39*q.pan_smooth).sqrt(),(0.5+0.39*q.pan_smooth).sqrt()];
        let end_gain=[(0.5-0.39*final_pan).sqrt(),(0.5+0.39*final_pan).sqrt()];
        let n=output.len().max(1) as f32;
        let step=q.rate as f64/rate as f64;
        let mut peak=0f32;
        let mut count=0usize;
        for out in output {
            if q.frames.len()<2 { break; }
            let f=q.cursor as f32;
            let [l,r]=q.frames[0];
            let [ln,rn]=q.frames[1];
            let left=l+(ln-l)*f;
            let right=r+(rn-r)*f;
            q.gain+=follow*(target-q.gain);
            peak=peak.max(((left+right)*0.5).abs());
            let [left,right]=q.filter.sample([left,right],route.muffle,alpha,follow);
            let mid=(left+right)*0.5;
            let side=(left-right)*0.155;
            let t=count as f32/n;
            out[0]+=(mid+side)*(start_gain[0]+t*(end_gain[0]-start_gain[0]))*q.gain;
            out[1]+=(mid-side)*(start_gain[1]+t*(end_gain[1]-start_gain[1]))*q.gain;
            count+=1;
            q.cursor+=step;
            while q.cursor>=1. && !q.frames.is_empty() {
                q.frames.pop_front();
                q.cursor-=1.;
            }
        }
        q.pan_smooth+=(final_pan-q.pan_smooth)*count as f32/n;
        q.position+=count as f64/rate as f64;
        q.peak=peak.max(q.peak*0.92);
        if q.frames.len()<(q.rate as usize*3)/2 { self.0.wake.notify_one(); }
    }
}
