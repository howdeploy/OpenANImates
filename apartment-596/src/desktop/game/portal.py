"""One local ScreenCast session. stdout carries the source geometry followed by RGBA frames."""
import os
import struct
import sys
import secrets

import gi
gi.require_version("Gst", "1.0")
from gi.repository import Gio, GLib, Gst

Gst.init(None)
bus = Gio.bus_get_sync(Gio.BusType.SESSION, None)
service = "org.freedesktop.portal.Desktop"
path = "/org/freedesktop/portal/desktop"
iface = "org.freedesktop.portal.ScreenCast"
loop = GLib.MainLoop()
V = GLib.Variant

def token():
    return "ani_" + secrets.token_hex(12)

def request(name, signature, *params, **opts):
    tid = token()
    opts["handle_token"] = V("s", tid)
    sender = bus.get_unique_name()[1:].replace(".", "_")
    reply_path = path+"/request/"+sender+"/"+tid
    result = []
    def reply(_bus, _name, _path, _iface, _signal, value, *_):
        result.append(value.unpack())
        loop.quit()
    event = bus.signal_subscribe(service, "org.freedesktop.portal.Request", "Response",
                                 reply_path, None, Gio.DBusSignalFlags.NONE, reply)
    try:
        bus.call_sync(service, path, iface, name, V(signature, (*params,opts)),
                      None, Gio.DBusCallFlags.NONE, 15000, None)
        if not result:
            loop.run()
        code, data = result[0]
        if code:
            raise SystemExit(0)
        return data
    finally:
        bus.signal_unsubscribe(event)

session = request("CreateSession","(a{sv})",session_handle_token=V("s",token()))["session_handle"]
props = bus.call_sync(service,path,"org.freedesktop.DBus.Properties","Get",
                      V("(ss)",(iface,"AvailableSourceTypes")),None,Gio.DBusCallFlags.NONE,5000,None)
types = props.unpack()[0] & 3
cursor = {}
try:
    modes = bus.call_sync(service,path,"org.freedesktop.DBus.Properties","Get",
                          V("(ss)",(iface,"AvailableCursorModes")),None,Gio.DBusCallFlags.NONE,5000,None)
    if modes.unpack()[0] & 2:
        cursor["cursor_mode"] = V("u",2)
except GLib.Error:
    pass
request("SelectSources","(oa{sv})",session,types=V("u",types),multiple=V("b",False),**cursor)
stream, info = request("Start","(osa{sv})",session,"")["streams"][0]
monitor = info.get("source_type")==1
size = info.get("logical_size",info.get("size",(0,0))) if monitor else (0,0)
origin = info.get("position",(-2147483648,-2147483648))
sys.stdout.buffer.write(struct.pack("<iiii",*size,*origin))
sys.stdout.buffer.flush()
handle, fds = bus.call_with_unix_fd_list_sync(service,path,iface,"OpenPipeWireRemote",
    V("(oa{sv})",(session,{})),None,Gio.DBusCallFlags.NONE,10000,None,None)
fd = fds.get(handle.unpack()[0])

pipeline = Gst.parse_launch(
    f"pipewiresrc fd={fd} path={int(stream)} do-timestamp=true ! "
    "queue leaky=downstream max-size-buffers=1 ! videorate name=pace drop-only=true max-rate=15 ! "
    "videoconvert ! videoscale add-borders=true ! video/x-raw,format=RGBA,width=1280,height=720,"
    "pixel-aspect-ratio=1/1 ! fdsink fd=1 sync=false")
def control(_fd, condition):
    value = sys.stdin.readline()
    if not value:
        loop.quit()
        return False
    fps = int(value)
    if fps:
        pipeline.get_by_name("pace").set_property("max-rate",fps)
    pipeline.set_state(Gst.State.PLAYING if fps else Gst.State.PAUSED)
    return True

GLib.io_add_watch(0,GLib.IO_IN|GLib.IO_HUP,control)
def message(_bus, msg):
    if msg.type in (Gst.MessageType.ERROR,Gst.MessageType.EOS):
        if msg.type==Gst.MessageType.ERROR:
            print(msg.parse_error()[0],file=sys.stderr)
        loop.quit()
watch = pipeline.get_bus()
watch.add_signal_watch()
watch.connect("message",message)
bus.signal_subscribe(service,"org.freedesktop.portal.Session","Closed",session,
                     None,Gio.DBusSignalFlags.NONE,lambda *_:loop.quit())
try:
    if pipeline.set_state(Gst.State.PLAYING) != Gst.StateChangeReturn.FAILURE:
        loop.run()
finally:
    pipeline.set_state(Gst.State.NULL)
    os.close(fd)
