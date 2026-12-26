use super::{recursive,Sender,SIZE,Area,Geometry};
use std::io::{Read,Write};
use std::process::{Child,Command,Stdio};
use std::sync::Arc;

pub(super) struct Source { worker: Child, fps: u32 }

impl Source {
    pub fn open(_index: usize, tx: Sender, area: Area) -> Result<Self,String> {
        // The helper owns one portal session and one PipeWire remote; no global screen service.
        let mut worker = Command::new("python3").args(["-I","-u","-c",include_str!("portal.py")])
            .env_remove("OPENANIMATES_API_KEY").env_remove("OPENANIMATES_DSH_API_KEY")
            .env_remove("OPENANIMATES_TELEGRAM_TOKEN").env_remove("OPENANIMATES_STT_KEY")
            .env_remove("OPENANIMATES_TTS_KEY")
            .stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().map_err(|e| e.to_string())?;
        let mut out = worker.stdout.take().ok_or("Missing portal output")?;
        let ru = super::super::russian();
        std::thread::spawn(move || {
            let mut header = [0;16];
            if out.read_exact(&mut header).is_err() { return; }
            let [w,h,x,y] = std::array::from_fn(|i|
                i32::from_le_bytes(header[i*4..i*4+4].try_into().unwrap()));
            if w>0 && h>0 {
                *area.lock().unwrap() = Some(Geometry {
                    size: eframe::egui::vec2(w as f32,h as f32),
                    origin: (x!=i32::MIN && y!=i32::MIN).then(|| eframe::egui::pos2(x as f32,y as f32)),
                });
            }
            loop {
                let mut pixels = vec![0;SIZE];
                if out.read_exact(&mut pixels).is_err() { break; }
                if recursive(&pixels) {
                    let msg = if ru { "Видна сама игра. Выбери другое окно или дисплей" }
                        else { "Game detected. Select a different window or display" };
                    let _ = tx.send(Err(msg.into()));
                    break;
                }
                if tx.send(Ok(Arc::new(pixels))).is_err() { break; }
            }
        });
        Ok(Self {worker,fps:15})
    }

    pub fn rate(&mut self, fps: u32) {
        if self.fps!=fps {
            if let Some(input) = &mut self.worker.stdin { let _ = writeln!(input,"{fps}"); }
            self.fps = fps;
        }
    }
}

impl Drop for Source {
    fn drop(&mut self) {
        // A pending system picker may still be inside a synchronous D-Bus call.
        drop(self.worker.stdin.take());
        let _ = self.worker.kill();
        let _ = self.worker.wait();
    }
}

// One absolute move after an explicit handoff. The compositor owns all actual
// clicks, scrolling and keyboard focus. Never emulate or replay a button.
pub(super) fn place_cursor(point: eframe::egui::Pos2, outputs: &[eframe::egui::Rect]) -> bool {
    if std::env::var_os("WAYLAND_DISPLAY").is_none() {
        use x11rb::{connection::Connection,protocol::xproto::ConnectionExt};
        let Ok((conn,i)) = x11rb::connect(None) else { return false };
        let Some(root) = conn.setup().roots.get(i) else { return false };
        let Ok(move_to) = conn.warp_pointer(x11rb::NONE,root.root,0,0,0,0,point.x as i16,point.y as i16)
            else { return false };
        return move_to.check().is_ok();
    }
    if !outputs.iter().any(|r| r.contains(point)) { return false; }
    let bounds = outputs.iter().copied().fold(eframe::egui::Rect::NOTHING,eframe::egui::Rect::union);
    let pos = point-bounds.min;
    use wayland_client::{Connection,Dispatch,QueueHandle,globals::{GlobalListContents,registry_queue_init},
                         protocol::wl_registry};
    use wayland_protocols_wlr::virtual_pointer::v1::client::{
        zwlr_virtual_pointer_manager_v1::ZwlrVirtualPointerManagerV1,
        zwlr_virtual_pointer_v1::ZwlrVirtualPointerV1,
    };
    struct Pointer;
    impl Dispatch<wl_registry::WlRegistry,GlobalListContents> for Pointer {
        fn event(_: &mut Self, _: &wl_registry::WlRegistry, _: wl_registry::Event,
                 _: &GlobalListContents, _: &Connection, _: &QueueHandle<Self>) {}
    }
    wayland_client::delegate_noop!(Pointer: ignore ZwlrVirtualPointerManagerV1);
    wayland_client::delegate_noop!(Pointer: ignore ZwlrVirtualPointerV1);
    let Ok(conn) = Connection::connect_to_env() else { return false };
    let Ok((globals,queue)) = registry_queue_init::<Pointer>(&conn) else { return false };
    let Ok(manager) = globals.bind::<ZwlrVirtualPointerManagerV1,_,_>(&queue.handle(),1..=2,())
        else { return false };
    let pointer = manager.create_virtual_pointer(None,&queue.handle(),());
    pointer.motion_absolute(0,pos.x as u32,pos.y as u32,bounds.width() as u32,bounds.height() as u32);
    pointer.frame();
    pointer.destroy();
    manager.destroy();
    conn.roundtrip().is_ok()
}
