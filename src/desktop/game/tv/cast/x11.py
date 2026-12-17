"""Private XComposite feed for one selected X11/XWayland client."""
import json
import os
import select
import shutil
import subprocess
import sys
import time
from pathlib import Path

from PIL import Image
from Xlib import X, XK, display, error, protocol
from Xlib.ext import composite

d = display.Display()
root = d.screen().root
pid_atom, title_atom, clients = map(d.intern_atom, ("_NET_WM_PID", "_NET_WM_NAME", "_NET_CLIENT_LIST"))
browsers = ("chromium", "chrome", "firefox", "brave", "vivaldi", "microsoft-edge", "opera")
size = (1280, 720)


def pid(w):
    prop = w.get_full_property(pid_atom, X.AnyPropertyType)
    return int(prop.value[0]) if prop and len(prop.value) else 0


def title(w):
    prop = w.get_full_property(title_atom, X.AnyPropertyType)
    return bytes(prop.value).decode("utf8", "replace") if prop else str(w.get_wm_name() or "")


def windows():
    prop = root.get_full_property(clients, X.AnyPropertyType)
    if prop and len(prop.value):
        items = [d.create_resource_object("window", int(i)) for i in prop.value]
    else:
        # Weston/WSLg can omit EWMH's client list and reparent each client
        # under an anonymous frame. Stop at the first owned window.
        items = []
        for frame in root.query_tree().children:
            try:
                if pid(frame):
                    items.append(frame)
                elif frame.get_attributes().map_state == X.IsViewable:
                    items.extend(frame.query_tree().children)
            except error.XError:
                continue
    for w in items:
        try:
            if w.get_attributes().map_state != X.IsViewable:
                continue
            name = " ".join(w.get_wm_class() or ()).lower()
            owner = pid(w)
            if owner and owner != os.getppid() and title(w):
                yield w.id, owner, title(w), any(b in name for b in browsers)
        except (error.XError, UnicodeError):
            continue


def launch(js):
    exe = next((shutil.which(x) for x in ("google-chrome-stable", "google-chrome", "chromium",
                "chromium-browser", "microsoft-edge-stable", "brave-browser", "vivaldi", "opera")
                if shutil.which(x)), None)
    if not exe:
        raise RuntimeError("Install Chromium or Chrome for TV browser")
    profile = Path(os.environ.get("XDG_CONFIG_HOME") or Path.home()/".config")/"OpenANImates"/"TV-Browser"
    profile.mkdir(mode=0o700, parents=True, exist_ok=True)
    env = os.environ.copy()
    env.pop("NODE_OPTIONS", None)
    env.pop("NODE_PATH", None)
    return subprocess.Popen(["node", "-e", js, exe, "--ozone-platform=x11",
                             "--user-data-dir="+str(profile), "--no-first-run",
                             "--no-default-browser-check", "--disable-backgrounding-occluded-windows",
                             "--disable-background-timer-throttling", "--disable-renderer-backgrounding",
                             "--window-size=1280,800", "--new-window", "https://www.youtube.com/"],
                            stdin=subprocess.PIPE, stdout=subprocess.PIPE, bufsize=0, env=env)


class Pointer:
    def __init__(self, win):
        self.win = win
        self.buttons = 0
        self.scroll = 0
        self.f = d.keysym_to_keycode(XK.string_to_keysym("f"))

    def send(self, x, y, pressed, held, wheel, full):
        point = root.translate_coords(self.win, x, y)
        # GTK and nested clients can select pointer events on a child
        # while the top-level window handles keyboard focus.
        target = self.win
        local = None
        if x >= 0:
            for _ in range(8):
                pt = target.translate_coords(self.win, x, y)
                if not pt.child:
                    break
                child = pt.child
                attrs = child.get_attributes()
                if not attrs.all_event_masks & (X.ButtonPressMask | X.PointerMotionMask):
                    break
                if pid(child) not in (0, pid(self.win)):
                    break
                target = child
                local = target.translate_coords(self.win, x, y)

        def emit(cls, detail, mask):
            key = mask in (X.KeyPressMask, X.KeyReleaseMask)
            dest = self.win if key else target
            ex,ey = (x,y) if key or local is None else (local.x,local.y)
            ev = cls(time=X.CurrentTime, root=root, window=dest, child=X.NONE,
                     root_x=point.x, root_y=point.y, event_x=ex, event_y=ey,
                     state=self.buttons, detail=detail, same_screen=1)
            dest.send_event(ev, event_mask=mask)

        emit(protocol.event.MotionNotify, 0, X.PointerMotionMask)
        for flag, num, mask in ((1,1,X.Button1Mask), (2,3,X.Button3Mask)):
            if pressed & flag and not self.buttons & mask:
                emit(protocol.event.ButtonPress, num, X.ButtonPressMask)
                self.buttons |= mask
            if self.buttons & mask and not held & flag:
                emit(protocol.event.ButtonRelease, num, X.ButtonReleaseMask)
                self.buttons &= ~mask
        self.scroll = 0 if x < 0 else self.scroll + wheel
        while abs(self.scroll) >= 120:
            button = 4 if self.scroll > 0 else 5
            emit(protocol.event.ButtonPress, button, X.ButtonPressMask)
            emit(protocol.event.ButtonRelease, button, X.ButtonReleaseMask)
            self.scroll += -120 if button == 4 else 120
        if full and self.f:
            emit(protocol.event.KeyPress, self.f, X.KeyPressMask)
            emit(protocol.event.KeyRelease, self.f, X.KeyReleaseMask)
        d.flush()


def capture(win, owner, host):
    if pid(win) != owner or not owner or owner == os.getppid():
        return
    win.change_attributes(event_mask=X.StructureNotifyMask)
    win.composite_redirect_window(composite.RedirectAutomatic)
    d.sync()
    pointer = Pointer(win)
    streams = {0:b""}
    if host:
        streams[host.stdout.fileno()] = b""
    def page(data):
        host.stdin.write((json.dumps(data)+"\n").encode())
    viewport = [0]*6
    next_frame = next_title = 0
    hidden = False
    geometry = None
    route = None
    while True:
        now = time.monotonic()
        if host and now >= next_title:
            page(title(win))
            next_title = now + .4
        if now >= next_frame:
            next_frame = now + (.45 if hidden else 1/30)
            while d.pending_events():
                if d.next_event().type == X.DestroyNotify:
                    return
            if pid(win) != owner:
                return
            if win.get_attributes().map_state != X.IsViewable:
                geometry = None
                continue
            g = win.get_geometry()
            if g.width*g.height > 16777216 or g.depth not in (24,32):
                raise ValueError("Unsupported surface")
            pix = win.composite_name_window_pixmap()
            try:
                raw = pix.get_image(0,0,g.width,g.height,X.ZPixmap,0xffffffff)
            except (error.BadMatch,error.BadDrawable):
                geometry = None
                continue
            finally:
                pix.free()
            image = Image.frombytes("RGB", (g.width,g.height), raw.data, "raw", "BGRX")
            vw,vh,x,y,w,h = viewport
            scale = g.width/vw if vw else 1
            toolbar = g.height-vh*scale
            left = top = 0
            if vw and w and h:
                left,top = round(x*scale),round(toolbar+y*scale)
                image = image.crop((left,top,left+round(w*scale),top+round(h*scale)))
            ratio = min(size[0]/image.width,size[1]/image.height)
            dest = tuple(max(1,round(v*ratio)) for v in image.size)
            ox,oy = ((v-n)//2 for v,n in zip(size,dest))
            geometry = (ox,oy,dest,left,top,ratio,scale,toolbar)
            output = Image.new("RGBA",size,"black")
            output.paste(image.resize(dest,Image.Resampling.NEAREST),(ox,oy))
            sys.stdout.buffer.write(output.tobytes())
        ready,_,_ = select.select(list(streams),[],[],max(0,next_frame-time.monotonic()))
        for fd in ready:
            data = os.read(fd,65536)
            if not data:
                return
            lines = (streams[fd]+data).split(b"\n")
            streams[fd] = lines.pop()
            for line in lines:
                if fd:
                    if line.startswith(b"["):
                        viewport=json.loads(line)
                    continue
                msg=json.loads(line)
                if isinstance(msg,dict):
                    hidden=msg["hidden"]
                    continue
                if pid(win)!=owner:
                    return
                x,y,pressed,held,wheel,full=msg
                dest_route=None
                if geometry:
                    ox,oy,(dw,dh),left,top,ratio,scale,toolbar=geometry
                    if ox<=x<ox+dw and oy<=y<oy+dh:
                        x,y=left+int((x-ox)/ratio),top+int((y-oy)/ratio)
                        dest_route="page" if host and y>=toolbar and viewport[0] else "window"
                if route!=dest_route:
                    if route=="page":
                        page([-1,-1,0,0,0])
                    elif route=="window":
                        pointer.send(-1,-1,0,0,0,False)
                    route=dest_route
                if route=="page":
                    page([x/scale,(y-toolbar)/scale,pressed,held,wheel])
                    if full:
                        page({"fullscreen":True})
                elif route=="window":
                    pointer.send(x,y,pressed,held,wheel,full)


def main():
    if sys.argv[1]=="list":
        print(json.dumps(list(windows())))
        return
    if not d.has_extension("Composite"):
        raise RuntimeError("XComposite unavailable")
    host=None
    try:
        if sys.argv[1]=="browser":
            host=launch(sys.argv[2]+"\ninput.on('close',()=>send('Browser.close').catch(()=>{}))")
            owner=int(host.stdout.readline())
            for _ in range(150):
                if host.poll() is not None:
                    return
                found=[i for i,p,_,_ in windows() if p==owner]
                if len(found)==1:
                    window=found[0]
                    break
                time.sleep(.1)
            else:
                return
        else:
            window,owner=map(int,sys.argv[1:3])
        capture(d.create_resource_object("window",window),owner,host)
    finally:
        if host:
            host.stdin.close()
        d.close()


if __name__=="__main__":
    main()
