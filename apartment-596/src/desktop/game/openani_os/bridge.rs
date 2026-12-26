//! A consented connection to the user's normal CanvasTTY. The game owns only the socket.
use super::tr;
use super::super::screens::Snapshot;
use serde_json::{json,Value};
use std::io::Read;
use std::path::{Path,PathBuf};
use std::process::{Command,Stdio};
use std::sync::{Arc,Mutex};
use std::time::Duration;
use tokio::{
    io::{AsyncBufReadExt,AsyncReadExt,AsyncWriteExt,BufReader,ReadHalf},
    sync::{mpsc,oneshot},
    time::{sleep,timeout},
};

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Config { canvastty: PathBuf }

fn executable() -> Result<PathBuf,String> {
    let dir=dirs::config_dir().ok_or("OpenANImates config")?.join("OpenANImates");
    let missing=tr("Укажи путь к сборке CanvasTTY в openani-os.json",
                   "Set the packaged CanvasTTY path in openani-os.json");
    let path=if let Some(path)=std::env::var_os("OPENANIMATES_CANVASTTY") {
        PathBuf::from(path)
    } else {
        let file=std::fs::File::open(dir.join("openani-os.json")).map_err(|_|missing)?;
        serde_json::from_reader::<_,Config>(file.take(8192)).map_err(|_|missing)?.canvastty
    };
    if !path.is_absolute() || !path.is_file() {return Err(missing.into());}
    Ok(path)
}

fn launch(path:&Path) -> Result<(),String> {
    // When the game itself is a service, put the user's workspace in a separate
    // service so quitting the game cannot tear down its PTYs.
    #[cfg(target_os="linux")]
    if std::env::var_os("INVOCATION_ID").is_some() {
        let mut unit=Command::new("systemd-run");
        unit.args(["--user","--collect","--quiet"]);
        for name in ["DISPLAY","WAYLAND_DISPLAY","XDG_SESSION_TYPE","XDG_CURRENT_DESKTOP","XAUTHORITY"] {
            if let Ok(value)=std::env::var(name) {unit.arg(format!("--setenv={name}={value}"));}
        }
        if unit.arg("--").arg(path).status().is_ok_and(|s|s.success()) {return Ok(());}
    }
    let mut cmd=Command::new(path);
    for (name,_) in std::env::vars_os() {
        let key=name.to_string_lossy();
        if key.starts_with("OPENANIMATES_") || key.starts_with("DSH_")
            || matches!(key.as_ref(),"CANVASTTY_OPENANI_OS"|"CANVASTTY_USER_DATA_DIR"|"CANVASTTY_NO_REOPEN"
                |"ELECTRON_RUN_AS_NODE"|"ELECTRON_RENDERER_URL"|"NODE_OPTIONS"|"NODE_PATH") {
            cmd.env_remove(name);
        }
    }
    if std::env::var_os("OPENANIMATES_PROFILE").is_some() {cmd.env_remove("XDG_DATA_HOME");}
    if let Some(home)=dirs::home_dir() {cmd.current_dir(home);}
    let mut app=cmd.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null())
        .spawn().map_err(|e|format!("CanvasTTY · {e}"))?;
    std::thread::spawn(move || {let _=app.wait();});
    Ok(())
}

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Session {
    version:u8,
    endpoint:PathBuf,
    token:String,
}

#[cfg(unix)]
type Pipe=tokio::net::UnixStream;
#[cfg(windows)]
type Pipe=tokio::net::windows::named_pipe::NamedPipeClient;

#[cfg(unix)]
fn private(meta:&std::fs::Metadata)->bool {
    use std::os::unix::fs::MetadataExt;
    meta.uid()==unsafe{libc::geteuid()} && meta.mode()&0o077==0
}

async fn connect(path:&Path) -> Option<Pipe> {
    let meta=path.symlink_metadata().ok()?;
    if !meta.is_file() || meta.len()>4096 {return None;}
    #[cfg(unix)]
    if !private(&meta) {return None;}
    let file=std::fs::File::open(path).ok()?;
    let session:Session=serde_json::from_reader(file.take(4096)).ok()?;
    if session.version!=2 || session.token.len()!=64 || !session.token.bytes().all(|c|c.is_ascii_hexdigit()) {
        return None;
    }
    let address=session.endpoint;
    #[cfg(unix)]
    let mut pipe={
        use std::os::unix::fs::FileTypeExt;
        let meta=address.symlink_metadata().ok()?;
        if !address.is_absolute() || address.file_name()?.to_str()? != "openani.sock"
            || !meta.file_type().is_socket() || !private(&meta) {return None;}
        Pipe::connect(address).await.ok()?
    };
    #[cfg(windows)]
    let mut pipe={
        let id=address.to_str()?.strip_prefix(r"\\.\pipe\canvastty-openani-")?;
        if id.len()!=32 || !id.bytes().all(|c|c.is_ascii_hexdigit()) {return None;}
        tokio::net::windows::named_pipe::ClientOptions::new().open(address).ok()?
    };
    pipe.write_all(format!("OA-CONNECT 2 {}\n",session.token).as_bytes()).await.ok()?;
    Some(pipe)
}

async fn attach()->Result<Pipe,String> {
    let config=dirs::config_dir().ok_or("CanvasTTY config")?;
    let files=["canvastty","CanvasTTY"].map(|app|config.join(app).join("openani-os-session.json"));
    let mut launched=false;
    loop {
        for file in &files {
            if let Some(pipe)=connect(file).await {return Ok(pipe);}
        }
        if !launched {
            launch(&executable()?)?;
            launched=true;
        }
        sleep(Duration::from_millis(150)).await;
    }
}

#[derive(Default)]
struct State {
    waiting: bool,
    connected: bool,
    picture: Option<Snapshot>,
    finished: Option<Result<(),String>>,
}

type Shared=Arc<Mutex<State>>;

pub(super) struct Client {
    tx: mpsc::Sender<Vec<u8>>,
    state: Shared,
    rate: u8,
    first_frame: Option<std::time::Instant>,
    _cancel: oneshot::Sender<()>,
}

impl Client {
    pub fn spawn() -> Result<Self,String> {
        let (tx,rx)=mpsc::channel(64);
        let (cancel,dropped)=oneshot::channel();
        let state=Shared::default();
        let data=state.clone();
        std::thread::Builder::new().name("openani-canvastty".into()).spawn(move || {
            let result=tokio::runtime::Builder::new_current_thread().enable_all().build()
                .map_err(|e|e.to_string()).and_then(|rt|rt.block_on(async {
                    tokio::select! {
                        _=dropped=>Ok(()),
                        result=run(rx,&data)=>result,
                    }
                }));
            data.lock().unwrap().finished=Some(result);
        }).map_err(|e|e.to_string())?;
        Ok(Self{tx,state,rate:0,first_frame:None,_cancel:cancel})
    }

    pub fn waiting(&self) -> bool { self.state.lock().unwrap().waiting }
    pub fn finished(&self) -> Option<Result<(),String>> { self.state.lock().unwrap().finished.take() }
    pub fn picture(&self) -> Option<Snapshot> { self.state.lock().unwrap().picture.clone() }

    fn send(&self,command:Value) {
        let mut line=command.to_string().into_bytes();
        line.push(b'\n');
        if let Err(mpsc::error::TrySendError::Full(_))=self.tx.try_send(line) {
            // Never drop a terminal key or button release and silently keep typing.
            self.state.lock().unwrap().finished=Some(Err(tr("CanvasTTY не принимает ввод",
                                                           "CanvasTTY input stalled").into()));
        }
    }

    pub fn input(&self,events:&[Value]) {
        if self.rate<=8 {return;}
        for batch in events.chunks(32) {
            self.send(json!({"op":"input","events":batch}));
        }
    }

    pub fn paste(&self) { if self.rate>8 { self.send(json!({"op":"paste"})); } }

    pub fn rate(&mut self,fps:u8) {
        {
            let mut state=self.state.lock().unwrap();
            if !state.connected {return;}
            if fps==0 || state.picture.is_some() {
                self.first_frame=None;
            } else if self.first_frame.get_or_insert_with(std::time::Instant::now).elapsed()>Duration::from_secs(12) {
                state.finished=Some(Err(tr("Нет изображения CanvasTTY","CanvasTTY sent no picture").into()));
                return;
            }
        }
        if self.rate!=fps {
            self.send(json!({"op":"rate","fps":fps}));
            self.rate=fps;
        }
    }
}

fn handshake_error()->String {
    tr("Открой версию CanvasTTY с OpenANI OS. Если запущена старая версия, сначала закрой её.",
       "Open CanvasTTY with OpenANI OS. Close the older version first if it is running.").into()
}

async fn run(mut rx:mpsc::Receiver<Vec<u8>>,state:&Shared) -> Result<(),String> {
    let pipe=timeout(Duration::from_secs(20),attach()).await.map_err(|_|handshake_error())??;
    let (out,mut input)=tokio::io::split(pipe);
    tokio::select! {
        result=frames(out,state)=>result,
        result=async {
            while let Some(bytes)=rx.recv().await {
                timeout(Duration::from_secs(3),input.write_all(&bytes)).await
                    .map_err(|_|tr("CanvasTTY не отвечает","CanvasTTY is not responding"))?
                    .map_err(|e|e.to_string())?;
            }
            Ok(())
        }=>result,
    }
}

async fn frames(output:ReadHalf<Pipe>,state:&Shared)->Result<(),String> {
    let mut pipe=BufReader::new(output);
    let mut line=Vec::new();
    let mut bytes=Vec::new();
    let mut waiting=false;
    let mut hello=false;
    let broken=tr("Повреждён кадр CanvasTTY","Invalid CanvasTTY frame");
    loop {
        line.clear();
        let mut header=(&mut pipe).take(256);
        let read=header.read_until(b'\n',&mut line);
        let n=if hello {read.await} else {
            timeout(Duration::from_secs(if waiting {125} else {5}),read).await.map_err(|_|handshake_error())?
        }.map_err(|_|broken)?;
        if n==0 {
            return Err(if waiting && !hello {
                tr("Подключение не подтверждено","Connection not approved").into()
            } else if hello {
                tr("CanvasTTY отключён","CanvasTTY disconnected").into()
            } else {handshake_error()});
        }
        if !line.ends_with(b"\n") {return Err(broken.into());}
        let line=std::str::from_utf8(&line).map_err(|_|broken)?.trim();
        if line=="OA-WAIT" && !hello && !waiting {
            waiting=true;
            state.lock().unwrap().waiting=true;
            continue;
        }
        if line=="OA-OS 2" && !hello && waiting {
            hello=true;
            let mut data=state.lock().unwrap();
            data.waiting=false;
            data.connected=true;
            continue;
        }
        if let Some(code)=line.strip_prefix("OA-ERROR ") {
            let message=match code {
                "busy"=>tr("Окно CanvasTTY занято другим подключением","CanvasTTY is already in use"),
                "input"=>tr("Ввод CanvasTTY недоступен","CanvasTTY input unavailable"),
                "denied"=>tr("Доступ к CanvasTTY отклонён","CanvasTTY access denied"),
                "revoked"=>tr("Доступ отключён в CanvasTTY","Disconnected in CanvasTTY"),
                _=>broken,
            };
            return Err(message.into());
        }
        if !hello {return Err(handshake_error());}
        let rect=line.strip_prefix("OA-FRAME ").ok_or(broken)?;
        let mut fields=rect.split_ascii_whitespace();
        let [width,height,x,y,w,h]=[();6].map(|_|fields.next().and_then(|n|n.parse::<usize>().ok()).unwrap_or(usize::MAX));
        if width>1920 || height>1080 || x>=width || y>=height || w==0 || h==0
            || w>width-x || h>height-y || fields.next().is_some() {return Err(broken.into());}
        bytes.resize(w*h*4,0);
        pipe.read_exact(&mut bytes).await.map_err(|_|broken)?;
        let mut data=state.lock().unwrap();
        if w==width && h==height {
            let next=Snapshot{pixels:Arc::new(std::mem::take(&mut bytes)),size:[width,height],patch:None};
            // Recycle only when the GL callback is no longer reading the previous frame.
            bytes=data.picture.replace(next).and_then(|p|Arc::try_unwrap(p.pixels).ok()).unwrap_or_default();
        } else {
            let current=data.picture.as_mut().filter(|p|p.size==[width,height]).ok_or(broken)?;
            current.patch=Some((Arc::downgrade(&current.pixels),[x,y,w,h]));
            let pixels=Arc::make_mut(&mut current.pixels);
            for (row,src) in bytes.chunks_exact(w*4).enumerate() {
                let start=((row+y)*width+x)*4;
                pixels[start..start+src.len()].copy_from_slice(src);
            }
        }
    }
}
