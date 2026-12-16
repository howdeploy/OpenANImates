"""One local WebRTC call. The parent owns Codex RPC, tool policy and cancellation."""
import asyncio
import base64
import json
import sys
import time
from fractions import Fraction
from uuid import uuid4

import av
from aiortc import AudioStreamTrack, RTCConfiguration, RTCPeerConnection, RTCSessionDescription

RATE = 24000
BLOCK = 480


def emit(**event):
    print(json.dumps(event, ensure_ascii=True), flush=True)


class PushToTalk(AudioStreamTrack):
    """Send only the supplied utterance; never opens an audio device."""
    def __init__(self):
        super().__init__()
        self.data = b""
        self.offset = 0
        self.start_time = None
        self.pts = 0

    async def recv(self):
        if self.start_time is None:
            self.start_time = time.monotonic()
        await asyncio.sleep(max(0, self.start_time + self.pts / RATE - time.monotonic()))
        size = BLOCK * 2
        data = self.data[self.offset:self.offset + size]
        self.offset += len(data)
        frame = av.AudioFrame(format="s16", layout="mono", samples=BLOCK)
        frame.planes[0].update(data.ljust(size, b"\0"))
        frame.sample_rate = RATE
        frame.time_base = Fraction(1, RATE)
        frame.pts = self.pts
        self.pts += BLOCK
        return frame


async def output(remote):
    resample = av.AudioResampler(format="s16", layout="mono", rate=RATE, frame_size=BLOCK)
    while True:
        for frame in resample.resample(await remote.recv()):
            raw = bytes(frame.planes[0])[:frame.samples * 2]
            emit(pcm=base64.b64encode(raw).decode("ascii"))


async def main():
    rtc = RTCPeerConnection(RTCConfiguration(iceServers=[]))
    source = PushToTalk()
    rtc.addTrack(source)
    channel = rtc.createDataChannel("oai-events")
    tasks = []

    @rtc.on("track")
    def on_track(track):
        if track.kind == "audio":
            tasks.append(asyncio.create_task(output(track)))

    @rtc.on("connectionstatechange")
    def state_changed():
        if rtc.connectionState == "failed":
            emit(error="WebRTC connection failed")

    @channel.on("message")
    def notice(message):
        if not isinstance(message, str) or len(message) > 65536:
            return
        event = json.loads(message)
        kind = event.get("type")
        if kind == "session.started":
            emit(ready=True)
        elif kind == "turn.done":
            turn = event.get("turn") or {}
            emit(turn=turn.get("id"), role=turn.get("role"), text=turn.get("transcript"))
        elif kind == "delegation.created":
            item = event.get("item") or {}
            if item.get("target") == "client":
                emit(delegation=item.get("id"), user=item.get("user_bidi_turn_id"))
        elif kind in ("error", "session.closed", "session.ended"):
            emit(error="Realtime " + kind)

    try:
        await rtc.setLocalDescription(await rtc.createOffer())
        emit(offer=rtc.localDescription.sdp)
        while line := await asyncio.to_thread(sys.stdin.buffer.readline):
            msg = json.loads(line)
            if "answer" in msg:
                await rtc.setRemoteDescription(RTCSessionDescription(msg["answer"], "answer"))
            elif "pcm" in msg:
                source.data = bytes(BLOCK * 10) + base64.b64decode(msg["pcm"], validate=True)
            elif "speak" in msg:
                payload = {"type": "session.context.append", "event_id": str(uuid4())}
                if "delegation" in msg:
                    payload = {"type": "delegation.context.append", "delegation_item_id": msg["delegation"]}
                payload.update(channel="speakable", content=[{"type": "input_text", "text": msg["speak"]}])
                channel.send(json.dumps(payload, ensure_ascii=False))
    finally:
        for task in tasks:
            task.cancel()
        await asyncio.gather(*tasks, return_exceptions=True)
        await rtc.close()


if __name__ == "__main__":
    asyncio.run(main())
