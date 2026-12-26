#!/usr/bin/env python3
"""OpenANI-1 as the local motion producer of OpenANImates.

Separates calm idle (no dialogue) from active audio-driven speech:
- In silence: calm breathing/posture around the relaxed standing pose (TAIL,
  damped torso/arms, closed neutral mouth with gentle natural blinking).
- During speech: smooth crossfade into full-amplitude audio-conditioned body
  gesticulation (d3 body flow + g5 AE) and 52-channel ARKit facial animation
  (g6 face flow), then smooth return to calm idle when the utterance finishes.

stdout carries the JSON-lines protocol and nothing else; logs go to stderr.
"""
import argparse
import json
import math
import os
import sys
import threading
import time
from pathlib import Path

protocol, sys.stdout = sys.stdout, sys.stderr   # nothing but the protocol may reach the host

import numpy as np
import torch
from scipy.spatial.transform import Rotation

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
from openani import features, garment as cloth, model
from openani.checkpoint import load_checkpoint
from openani.data import MEL_BEFORE, RATE, log_mel, read_wav, relative, turn_states
from openani.generate import Steering, strength
from openani.gestures import CLIPS, Pinned
from openani.live import tether
from openani.model import (
    FACE_DIM,
    HISTORY,
    MEL_BINS,
    MEL_FRAMES,
    PAUSE,
    SPEAKING,
    TAIL,
    WINDOW,
)
from rig import Rig

FPS, AHEAD, STEPS = 30, 1.6, 4   # frames/s; lookahead seconds (prefetched async); flow steps of the distilled student
DEFAULT_FACE = HERE / "openani-1-face.safetensors"
DEFAULT_CLIPS = HERE / "gesture-clips"
DEFAULT_HF_REPO = os.environ.get("OPENANI_HF_REPO", "howdeploy/OpenANI-1")


def ensure_weight(path: Path, hf_repo: str, required: bool = True) -> Path | None:
    """Return local checkpoint `path`, downloading it from Hugging Face if missing."""
    if path.is_file():
        return path
    repo = (hf_repo or "").strip().strip("/")
    if not repo:
        if required:
            raise FileNotFoundError(f"Missing OpenANI-1 weight {path} and OPENANI_HF_REPO is empty")
        return None
    base = os.environ.get("HF_ENDPOINT", "https://huggingface.co").rstrip("/")
    url = f"{base}/{repo}/resolve/main/{path.name}"
    part = path.with_suffix(path.suffix + ".part")
    path.parent.mkdir(parents=True, exist_ok=True)
    print(f"OpenANI-1 downloading {path.name} from {url} ...", file=sys.stderr, flush=True)
    try:
        import urllib.request
        headers = {"User-Agent": "OpenANImates/0.0.1-alpha"}
        token = os.environ.get("HF_TOKEN") or os.environ.get("HUGGING_FACE_HUB_TOKEN")
        if token:
            headers["Authorization"] = f"Bearer {token.strip()}"
        req = urllib.request.Request(url, headers=headers)
        with urllib.request.urlopen(req, timeout=120) as resp, open(part, "wb") as out:
            while True:
                chunk = resp.read(1024 * 1024)
                if not chunk:
                    break
                out.write(chunk)
        os.replace(part, path)
        print(f"OpenANI-1 downloaded {path.name} ({path.stat().st_size / (1024 * 1024):.1f} MiB)", file=sys.stderr, flush=True)
        return path
    except Exception as exc:
        try:
            if part.exists():
                part.unlink()
        except OSError:
            pass
        print(f"OpenANI-1 download failed for {path.name}: {exc}", file=sys.stderr, flush=True)
        if required:
            raise
        return None

ARKIT_52 = (
    "eyeBlinkLeft", "eyeLookDownLeft", "eyeLookInLeft", "eyeLookOutLeft", "eyeLookUpLeft", "eyeSquintLeft", "eyeWideLeft",
    "eyeBlinkRight", "eyeLookDownRight", "eyeLookInRight", "eyeLookOutRight", "eyeLookUpRight", "eyeSquintRight", "eyeWideRight",
    "jawForward", "jawLeft", "jawRight", "jawOpen",
    "mouthClose", "mouthFunnel", "mouthPucker", "mouthLeft", "mouthRight",
    "mouthSmileLeft", "mouthSmileRight", "mouthFrownLeft", "mouthFrownRight",
    "mouthDimpleLeft", "mouthDimpleRight", "mouthStretchLeft", "mouthStretchRight",
    "mouthRollLower", "mouthRollUpper", "mouthShrugLower", "mouthShrugUpper",
    "mouthPressLeft", "mouthPressRight", "mouthLowerDownLeft", "mouthLowerDownRight",
    "mouthUpperUpLeft", "mouthUpperUpRight",
    "browDownLeft", "browDownRight", "browInnerUp", "browOuterUpLeft", "browOuterUpRight",
    "cheekPuff", "cheekSquintLeft", "cheekSquintRight", "noseSneerLeft", "noseSneerRight",
    "tongueOut",
)

UPPER_ARM_JOINTS = {
    side + part
    for side in ("left", "right")
    for part in ("Shoulder", "UpperArm", "LowerArm")
}

HAND_JOINTS = {
    side + part
    for side in ("left", "right")
    for part in (
        "Hand",
        "ThumbMetacarpal", "ThumbProximal", "ThumbDistal",
        "IndexProximal", "IndexIntermediate", "IndexDistal",
        "MiddleProximal", "MiddleIntermediate", "MiddleDistal",
        "RingProximal", "RingIntermediate", "RingDistal",
        "LittleProximal", "LittleIntermediate", "LittleDistal",
    )
}


def smoothstep(t):
    t = max(0.0, min(1.0, float(t)))
    return t * t * (3.0 - 2.0 * t)


def idle_blink(time_sec):
    """Natural periodic eye blink every ~4.2 s (duration ~0.16 s)."""
    cycle = 4.2
    phase = (time_sec + 1.1) % cycle
    if phase < 0.07:
        return smoothstep(phase / 0.07)
    if phase < 0.16:
        return 1.0 - smoothstep((phase - 0.07) / 0.09)
    return 0.0


def pelvis_tilt(frame):
    """Vertical component of the generated pelvis lateral axis, independent of yaw."""
    w, x, y, z = frame[183:187]
    return float(2 * (x * y + w * z))


class AudioTimeline:
    """Continuous 24 kHz mono float32 speech buffer aligned to the 30 fps frame clock."""

    def __init__(self, mel_mean, mel_std):
        self.mel_mean = float(mel_mean)
        self.mel_std = float(mel_std)
        self.silence_mel = float((np.log(1e-5) - self.mel_mean) / self.mel_std)
        self.step = RATE // FPS  # 800 samples per 30 fps pose frame
        self.segments = []       # list of (start_frame, end_frame, pcm_float32, state_array)
        self.last_speech_end = -1000

    def add(self, start_frame, pcm):
        pcm = np.asarray(pcm, dtype=np.float32)
        if pcm.size == 0:
            return start_frame
        frames = max(1, int(np.ceil(len(pcm) / self.step)))
        if self.segments:
            prev_end = self.segments[-1][1]
            if start_frame < prev_end:
                start_frame = prev_end
        states, speech_end = turn_states(pcm, frames)
        end_frame = start_frame + frames
        self.segments = (self.segments + [(start_frame, end_frame, pcm, states)])[-32:]
        self.last_speech_end = max(self.last_speech_end, start_frame + speech_end)
        return start_frame

    def clear_after(self, frame):
        kept = []
        new_end = -1000
        for s, e, pcm, states in self.segments:
            if s >= frame:
                continue
            if e > frame:
                cut_frames = max(0, frame - s)
                pcm = pcm[: cut_frames * self.step]
                states = states[:cut_frames]
                e = s + cut_frames
            if e > s:
                kept.append((s, e, pcm, states))
                new_end = max(new_end, e)
        self.segments = kept
        self.last_speech_end = min(self.last_speech_end, max(new_end, frame))

    def snapshot(self):
        return list(self.segments), self.last_speech_end

    def has_audio_near(self, frame, segments=None):
        segs = self.segments if segments is None else segments
        for s, e, _, _ in segs:
            if s - FPS <= frame <= e + int(1.5 * FPS):
                return True
        return False

    def speech_envelope(self, frame, fade_in=7.0, fade_out=20.0, segments=None, body_motion=False):
        """Fade speech in and out. Only body motion follows pauses inside the utterance."""
        segs = self.segments if segments is None else segments
        weight = 0.0
        for s, e, _, states in segs:
            if frame < s - 1 or frame > e + fade_out:
                continue
            w = smoothstep((min(frame, e) - s + 1.0) / fade_in)
            if frame > e:
                w *= 1.0 - smoothstep((frame - e) / fade_out)
            if body_motion:
                # Soften pauses without cutting the face track or snapping on a syllable.
                idx = max(0, min(int(frame - s), len(states) - 1))
                voiced = states[max(0, idx - 4):idx + 5] == SPEAKING
                w *= (0.50 + 0.50 * float(voiced.mean())) * min(1., 0.72 + (e - s) / (5 * FPS))
            if w > weight:
                weight = w
        return weight

    def window_conditioning(self, first_frame, device, audio_snap=None):
        """Return (mel [1, 80, 72], turn_id, remaining [1, 2], speaking_bool) for [first_frame, first_frame + WINDOW)."""
        if audio_snap is None:
            segments, last_speech_end = self.segments, self.last_speech_end
        else:
            segments, last_speech_end = audio_snap
        if not self.has_audio_near(first_frame, segments=segments):
            mel = torch.full((1, MEL_BINS, MEL_FRAMES), self.silence_mel, device=device)
            # TAIL is trained in both d3 body and g6/face (unlike LISTENING which g6/face never saw).
            turn = torch.tensor([TAIL], device=device)
            remaining = torch.tensor([[-0.5, 1.0]], device=device)
            return mel, turn, remaining, False

        lead_frames = MEL_BEFORE // 2  # 14 pose frames
        total_pose_frames = lead_frames + (MEL_FRAMES - MEL_BEFORE) // 2 + 2  # 38 pose frames
        buf_start = first_frame - lead_frames
        buf = np.zeros(total_pose_frames * self.step + 1024, dtype=np.float32)

        for s, e, pcm, _ in segments:
            ov_start = max(s, buf_start)
            ov_end = min(e, buf_start + total_pose_frames)
            if ov_end <= ov_start:
                continue
            src_lo = (ov_start - s) * self.step
            dst_lo = (ov_start - buf_start) * self.step
            length = min(len(pcm) - src_lo, len(buf) - dst_lo, (ov_end - ov_start) * self.step)
            if length > 0:
                buf[dst_lo : dst_lo + length] = pcm[src_lo : src_lo + length]

        mel_np = log_mel(buf, total_pose_frames)[:MEL_FRAMES]
        if len(mel_np) < MEL_FRAMES:
            pad = np.full((MEL_FRAMES - len(mel_np), MEL_BINS), np.log(1e-5), dtype=np.float32)
            mel_np = np.concatenate((mel_np, pad), axis=0)
        mel_np = (mel_np - self.mel_mean) / self.mel_std
        mel = torch.from_numpy(mel_np.T.copy()).unsqueeze(0).to(device)

        mid = first_frame + WINDOW // 2
        turn_id = None
        for s, e, _, states in segments:
            if s <= mid < e:
                turn_id = int(states[mid - s])
                break
        if turn_id is None:
            turn_id = PAUSE if mid < last_speech_end else TAIL
        left = float(np.clip((last_speech_end - first_frame) / FPS, -2.0, 8.0))
        remaining = torch.tensor([[left / 4.0, 1.0]], dtype=torch.float32, device=device)
        speaking = turn_id in (SPEAKING, PAUSE) or mid <= last_speech_end + 8
        return mel, torch.tensor([turn_id], device=device), remaining, speaking


class GestureTimeline:
    """Scheduled body gestures (heart, wave, etc.) aligned to the 30 fps frame clock."""

    def __init__(self, known, clips_dir):
        self.known = list(known)
        self.clips_dir = clips_dir if clips_dir and clips_dir.is_dir() else None
        self.items = []  # list of (name, start_frame, end_frame, pinned_or_none)

    def add(self, name, start_frame, duration_sec):
        if name not in self.known:
            return None
        dur = max(2.0, min(8.0, float(duration_sec)))
        frames = int(round(dur * FPS))
        pinned = None
        if self.clips_dir is not None and name in CLIPS and (self.clips_dir / name / "motion.npz").is_file():
            try:
                # The push and return in heart-send are part of its hold.
                _, (first, hold, release, last), (minimum, _) = CLIPS[name]
                dur = max(dur, (hold - first + minimum + last - release) / FPS)
                pinned = Pinned(name, start_frame / FPS, dur, source=self.clips_dir)
                frames = len(pinned.clip)
            except Exception as exc:
                print(f"OpenANI-1 gesture clip load error ({name}): {exc}", file=sys.stderr, flush=True)
        end_frame = start_frame + frames
        # Replace any overlapping future gesture so the new command takes effect cleanly.
        self.items = [it for it in self.items if it[2] <= start_frame][-15:]
        self.items.append((name, start_frame, end_frame, pinned))
        return start_frame

    def snapshot(self):
        return list(self.items)

    def window_conditioning(self, first_frame, device, snap=None):
        items = self.items if snap is None else snap
        gesture_id = torch.zeros(1, dtype=torch.long, device=device)
        cue = torch.zeros(1, 2, device=device)
        active_pinned = []
        for name, begin_f, end_f, pinned in items:
            if begin_f - WINDOW <= first_frame < end_f and name in self.known:
                gesture_id[0] = self.known.index(name) + 1
                cue[0, 0] = (first_frame - begin_f) / FPS / 4.0
                cue[0, 1] = (end_f - first_frame) / FPS / 4.0
                if pinned is not None:
                    active_pinned.append(pinned)
        return gesture_id, cue, active_pinned

    def heart_envelope(self, frame, fade_in=10.0, fade_out=14.0, snap=None):
        """Smooth [0..1] envelope specifically for symmetric two-handed hearts (`heart`, `heart-send`)."""
        items = self.items if snap is None else snap
        weight = 0.0
        for name, s, e, _ in items:
            if name not in ("heart", "heart-send"):
                continue
            if frame < s or frame > e + fade_out:
                continue
            if s <= frame <= e:
                w = smoothstep((frame - s) / fade_in)
            elif e < frame <= e + fade_out:
                w = 1.0 - smoothstep((frame - e) / fade_out)
            else:
                w = 0.0
            weight = max(weight, w)
        return weight

    def envelope(self, frame, fade_in=6.0, fade_out=14.0, snap=None):
        """Smooth [0..1] envelope: 1.0 during a commanded gesture so arms aren't damped in silence."""
        items = self.items if snap is None else snap
        weight = 0.0
        for _, s, e, _ in items:
            if frame < s - 2 or frame > e + fade_out:
                continue
            if s <= frame <= e:
                w = smoothstep((frame - s + 2.0) / fade_in)
            elif e < frame <= e + fade_out:
                w = 1.0 - smoothstep((frame - e) / fade_out)
            else:
                w = smoothstep((frame - (s - 2.0)) / fade_in)
            if w > weight:
                weight = w
        return weight


class Body:
    """Continuous OpenANI-1 body + face generator."""

    def __init__(self, pack, face_pack, device, style, seed, leash, clips_dir=None):
        self.device = device
        self.leash = leash
        self.fixed_style = style
        self.ae = model.MotionAutoencoder(**pack["ae"]["options"]).to(device).eval()
        self.ae.load_state_dict(pack["ae"]["weights"])
        self.gestures = list(pack["body"]["gestures"])
        self.flow = model.body_flow(gestures=max(len(self.gestures), 1), **pack["body"]["options"]).to(device).eval()
        self.flow.load_state_dict(pack["body"]["weights"])
        self.stats = {key: value.to(device) if torch.is_tensor(value) else value for key, value in pack["body"]["stats"].items()}
        self.offsets = pack["body"]["offsets"]
        self.rest = pack["rest"]
        self.unnamed_style = self.flow.condition.style.num_embeddings - 1
        if style is not None and not 0 <= style < self.unnamed_style:
            raise ValueError(f"--style must be in 0..{self.unnamed_style - 1}")
        self.noise = torch.Generator(device=device).manual_seed(seed)
        self.steering = Steering()
        self.worn = cloth.describe(cloth.none(1, device))
        self.audio = AudioTimeline(self.stats["mel_mean"], self.stats["mel_std"])
        self.gestures_tl = GestureTimeline(self.gestures, clips_dir)
        self.shown = None

        self.face_flow = None
        self.face_stats = None
        self.face_rest = None
        self.face_shown = None
        if face_pack is not None:
            options = dict(face_pack["options"])
            options["gestures"] = max(len(face_pack.get("gestures", ())), 1)
            net = model.face_flow(**options).to(device).eval()
            net.load_state_dict(face_pack["ema"], strict=False)
            self.face_flow = net
            self.face_stats = {key: value.to(device) if torch.is_tensor(value) else value for key, value in face_pack["stats"].items()}
            mean = self.face_stats["face_mean"].detach().float().cpu().numpy()
            self.face_rest = np.repeat(mean[None, :], HISTORY, axis=0).astype(np.float32)

    @torch.no_grad()
    def window(self, first_frame, audio_snap=None, worn_snap=None, gesture_snap=None, preset=None):
        mel, turn, remaining, speaking = self.audio.window_conditioning(first_frame, self.device, audio_snap=audio_snap)
        gesture_id, cue, active_pinned = self.gestures_tl.window_conditioning(first_frame, self.device, snap=gesture_snap)
        gesturing = bool(gesture_id.item() > 0)
        garment = self.worn if worn_snap is None else worn_snap
        # Keep a manner for a whole phrase. Rewinding the lookahead must select the same style.
        style_id = self.fixed_style
        if style_id is None:
            phrase = first_frame
            if audio_snap:
                for start, end, _, _ in audio_snap[0]:
                    if start - MEL_BEFORE // 2 <= first_frame < end:
                        phrase = start
                        break
            style_id = {"calm": 54, "weight-shift": 41,
                        "lively": (18, 41)[(phrase // (24 * FPS)) % 2]}.get(preset, 18)
            if style_id >= self.unnamed_style:
                style_id = 0
        style = torch.full((1,), style_id, dtype=torch.long, device=self.device)
        if self.shown is None:
            start, root, yaw = self.rest, (0.0, 0.0), 0.0
        else:
            start = features.encode(self.shown[-HISTORY:])[0]
            # Gentle pull toward rest pose in silence so idle stays centered without window-edge jerks.
            leash = self.leash * 0.2 if (speaking or gesturing) else max(self.leash, 0.05)
            start = start + leash * (np.asarray(self.rest, np.float32) - start)
            forward = Rotation.from_quat(self.shown[-1, 183:187], scalar_first=True).apply([0, 0, 1])
            root, yaw = (float(self.shown[-1, 0]), float(self.shown[-1, 2])), float(np.arctan2(forward[0], forward[2]))

        stats = self.stats
        history = ((torch.from_numpy(np.asarray(start, np.float32)).to(self.device) - stats["mean"]) / stats["std"])[None]
        across, ahead, heading = (float(v) for v in relative(root[0], root[1], yaw, 0.0, 0.0, 0.0))
        anchor = torch.tensor([[np.sin(heading), 1 - np.cos(heading), 3 * across, 3 * ahead]], dtype=torch.float32, device=self.device)
        command = torch.from_numpy(self.steering.command(across, ahead, heading))[None].to(self.device)
        nothing = torch.zeros(1, dtype=torch.long, device=self.device)
        zero_cue = torch.zeros(1, 2, device=self.device)
        noise = torch.randn(1, model.LATENT_TOKENS, model.LATENT_DIM, device=self.device, generator=self.noise)

        if speaking:
            style_guidance, audio_guidance = strength(style_id, 1.5, 1.5)
        elif gesturing:
            style_guidance, audio_guidance = 1.0, 1.5
        else:
            style_guidance, audio_guidance = 1.0, 1.0

        latent = self.flow.sample(
            history, mel, turn, remaining, style, gesture_id, cue, anchor,
            steps=STEPS, guidance=audio_guidance, noise=noise,
            style_guidance=style_guidance, null_style=self.unnamed_style,
            garment=garment, command=command,
        ) * stats["latent_std"]
        made = (self.ae.decode(history, latent)[0].float() * stats["std"] + stats["mean"]).cpu().numpy()
        for pinned in active_pinned:
            pinned.apply(made, first_frame)
        frames = features.decode(np.concatenate((np.asarray(start, np.float32)[-1:], made)), self.offsets, root, yaw)
        frames = tether(frames, (0.0, 0.0, 0.0), 1.0)
        self.shown = frames[1:]

        face_frames = None
        if self.face_flow is not None:
            audio_segs = None if audio_snap is None else audio_snap[0]
            if speaking or self.audio.speech_envelope(first_frame + WINDOW // 2, fade_out=12.0, segments=audio_segs) > 0.005:
                fstats = self.face_stats
                fstart = self.face_rest if self.face_shown is None else self.face_shown[-HISTORY:]
                fhist = ((torch.from_numpy(np.asarray(fstart, np.float32)).to(self.device) - fstats["face_mean"]) / fstats["face_std"])[None]
                fnoise = torch.randn(1, WINDOW, FACE_DIM, device=self.device, generator=self.noise)
                known = self.face_flow.condition.style.num_embeddings
                fstyle = style if style_id < known else torch.zeros_like(style)
                fmel = mel
                if "mel_mean" in fstats and "mel_std" in fstats:
                    raw_mel = mel * float(stats["mel_std"]) + float(stats["mel_mean"])
                    fmel = (raw_mel - fstats["mel_mean"]) / fstats["mel_std"]
                face_norm = self.face_flow.sample(
                    fhist, fmel, turn, remaining, fstyle, nothing, zero_cue, anchor,
                    steps=STEPS, noise=fnoise,
                )
                face_frames = (face_norm[0] * fstats["face_std"] + fstats["face_mean"]).clamp(0.0, 1.0).float().cpu().numpy()
                self.face_shown = face_frames
            else:
                # Calm silence: keep face neutral without hallucinating speech movements.
                face_frames = np.zeros((WINDOW, FACE_DIM), dtype=np.float32)
                self.face_shown = None
        return frames, face_frames


def send(message):
    print(json.dumps(message, separators=(",", ":")), file=protocol, flush=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--model", type=Path, default=HERE / "openani-1-body.safetensors")
    parser.add_argument("--face", type=Path, default=DEFAULT_FACE)
    parser.add_argument("--clips", type=Path, default=DEFAULT_CLIPS)
    parser.add_argument("--hf-repo", default=DEFAULT_HF_REPO, help="Hugging Face repo id for automatic weight download")
    parser.add_argument("--avatar", type=Path, required=True, help="the GLB or VRM avatar shown by the host")
    parser.add_argument("--style", type=int, help="pin motion style 0..82 instead of following the host preset")
    parser.add_argument("--seed", type=int, default=int(time.time()) % 100000)
    parser.add_argument("--leash", type=float, default=0.03,
                        help="share of the way back to the relaxed pose every idle window starts with, 0..1")
    parser.add_argument("--device", default="cuda" if torch.cuda.is_available() else "cpu")
    args = parser.parse_args()
    first = json.loads(sys.stdin.readline())
    if first.get("type") != "init" or first.get("version") != 1:
        raise SystemExit("OpenANI-1: the host did not start with init, version 1")
    model_path = ensure_weight(args.model, args.hf_repo, required=True)
    face_path = ensure_weight(args.face, args.hf_repo, required=False) if args.face else None
    pack = load_checkpoint(model_path)
    face_pack = load_checkpoint(face_path) if face_path and face_path.is_file() else None
    rig = Rig(args.avatar, pack["rig"], set(first["bones"]))
    body = Body(pack, face_pack, args.device, args.style, args.seed, min(max(args.leash, 0.0), 1.0), clips_dir=args.clips)
    rest_frame = features.decode(body.rest[-1:], body.offsets)
    reference = rig.rotations(rest_frame)
    neutral_tilt = pelvis_tilt(rest_frame[0])
    made = []           # body rotations per frame
    face_made = []      # [52] ARKit face weights per frame (or None)
    source = []         # corresponding model body frames for rewinding
    face_source = []    # corresponding model face frames for rewinding
    worn = cloth.none()[0].tolist()
    last_sample = None
    base = 0            # frame index of made[0]
    target_until = int(AHEAD * FPS) + WINDOW
    generation = 0
    needs_resync = False
    stop_worker = False
    worker_error = None
    idle_cfg = (0.26, 0.14, 0.07, 0.50)  # (torso_gain, arm_gain, hand_gain, smoothing)
    last_idle_wire = None
    preset = None
    expression = 1.0
    ema_rotvec = {}
    lock = threading.Lock()
    cond = threading.Condition(lock)

    def rig_rotations(frames, start_frame, audio_snap, gesture_snap, settings, previous):
        preset, expression, idle_cfg = settings
        heart_env = np.array(
            [body.gestures_tl.heart_envelope(start_frame - 1 + idx, snap=gesture_snap) for idx in range(len(frames))],
            dtype=np.float32,
        )
        rotations = rig.rotations(frames, heart_weight=heart_env)
        speech_gain = {"calm": 0.70, "weight-shift": 0.90}.get(preset, 1.0)
        rhythm = 1.0
        if preset is not None:
            seconds = (start_frame - 1 + np.arange(len(frames))) / FPS
            rhythm = expression * (0.90 + 0.10 * np.sin(seconds * 0.53) + 0.06 * np.sin(seconds * 1.19))
        # Per-frame activity envelope (speech or commanded gesture) across [start_frame - 1 .. start_frame + WINDOW - 1]
        env = np.array(
            [
                max(
                    body.audio.speech_envelope(start_frame - 1 + idx, fade_in=7.0, fade_out=22.0, segments=audio_snap[0],
                                              body_motion=preset is not None) * speech_gain,
                    body.gestures_tl.envelope(start_frame - 1 + idx, snap=gesture_snap),
                )
                for idx in range(len(frames))
            ],
            dtype=np.float32,
        )
        torso_gain, arm_gain, hand_gain, smooth_amt = idle_cfg
        # Continuous stateful EMA across window boundaries so smoothing never introduces window seams.
        alpha_idle = 1.0 - 0.86 * smooth_amt
        for name in list(rotations):
            if name == "hips" or name.endswith(("Leg", "Foot", "Toes")):
                del rotations[name]
                continue
            if name in HAND_JOINTS:
                idle_gain = hand_gain
            elif name in UPPER_ARM_JOINTS:
                idle_gain = arm_gain
            else:
                idle_gain = torso_gain
            idle_gain *= rhythm
            active_target = np.maximum(1.0, idle_gain)
            gains = idle_gain + (active_target - idle_gain) * env
            if np.any(np.abs(gains - 1.0) > 1e-3) or smooth_amt > 0.01:
                neutral = Rotation.from_quat(reference[name])
                rel = neutral.inv() * Rotation.from_quat(rotations[name])
                rv = rel.as_rotvec()
                if smooth_amt > 0.01:
                    prev = ema_rotvec.get(name, rv[0].copy())
                    filtered = np.empty_like(rv)
                    # Index zero is the previous window's last frame, not a new sample.
                    filtered[0] = prev
                    for i in range(1, len(rv)):
                        # Keep speech and commanded gestures crisp while damping idle jitter.
                        a = alpha_idle + (1.0 - alpha_idle) * float(env[i])
                        prev = a * rv[i] + (1.0 - a) * prev
                        filtered[i] = prev
                    ema_rotvec[name] = prev.copy()
                    rv = filtered
                else:
                    ema_rotvec[name] = rv[-1].copy()
                rotations[name] = (neutral * Rotation.from_rotvec(gains[:, None] * rv)).as_quat()
        window = [{name: values[i] for name, values in rotations.items()} for i in range(len(frames))]
        if previous and rotations:
            # Align the seam in joint space and carry the outgoing angular velocity
            # briefly into the next window. Do not extrapolate a fast wrist flick.
            def at(row):
                return Rotation.from_quat([row[name] for name in rotations])

            last = at(previous[-1])
            correction = last * at(window[0]).inv()
            gap = correction.as_rotvec()
            tangent = np.zeros_like(gap)
            if len(previous) == 2:
                outgoing = last * at(previous[-2]).inv()
                incoming = correction * at(window[1]) * last.inv()
                tangent = (outgoing * incoming.inv()).as_rotvec()
                tangent *= 0.045 / np.maximum(0.045, np.linalg.norm(tangent, axis=1, keepdims=True))
            span = min(len(window), 9)
            for i in range(1, span):
                left = 1.0 - i / span
                fade = Rotation.from_rotvec(gap * smoothstep(left))
                lead = Rotation.from_rotvec(tangent * (i * left * left))
                window[i] = dict(zip(rotations, (lead * fade * at(window[i])).as_quat()))
        return window[1:]

    def rewind_future_locked(from_frame=None):
        """Trim pre-generated future frames starting at `from_frame` (must hold `lock`).
        Preserves a minimal 2-frame cushion past `last_sample` so live playback never stalls
        while still honoring explicit caller offsets (`speech_clear`, `garment`, `speech`)."""
        nonlocal generation, needs_resync
        if from_frame is None:
            from_frame = 0 if last_sample is None else last_sample + 4
        elif last_sample is not None:
            from_frame = max(from_frame, last_sample + 2)
        keep = max(0, min(len(made), from_frame - base))
        # A window can still be in flight even when there are no cached frames to trim.
        del made[keep:]
        del source[keep:]
        del face_made[keep:]
        del face_source[keep:]
        generation += 1
        needs_resync = True
        cond.notify_all()

    def resync_body_from_source(src_tail, fsrc_tail):
        if src_tail:
            body.shown = np.stack([src_tail[0]] * (HISTORY - len(src_tail)) + src_tail)
            if fsrc_tail:
                body.face_shown = np.stack([fsrc_tail[0]] * (HISTORY - len(fsrc_tail)) + fsrc_tail)
            else:
                body.face_shown = None
        else:
            body.shown = None
            body.face_shown = None

    def append_window_locked(frames, window, face_frames, shaped, first_frame, gen):
        nonlocal base
        if gen != generation or first_frame != base + len(made):
            return False
        made.extend(window)
        source.extend(frames[1:])
        if face_frames is not None:
            face_made.extend(shaped)
            face_source.extend(face_frames)
        safe_keep_from = max(0, (last_sample or 0) - base - 2 * FPS)
        drop = min(len(made) - 6 * FPS, safe_keep_from)
        if drop > 0:
            del made[:drop]
            del source[:drop]
            if face_made:
                del face_made[:drop]
                del face_source[:drop]
            base += drop
        cond.notify_all()
        return True

    def generate_window():
        nonlocal needs_resync
        # Sampling must be able to read the current pose while the next twelve
        # frames are generated, retargeted and joined to the previous motion.
        with lock:
            gen = generation
            first_frame = base + len(made)
            previous = made[-2:]
            audio_snap = body.audio.snapshot()
            gesture_snap = body.gestures_tl.snapshot()
            worn_snap = body.worn
            settings = (preset, expression, idle_cfg)
            resync = needs_resync
            if resync:
                src_tail = source[-HISTORY:]
                fsrc_tail = face_source[-HISTORY:]
                needs_resync = False
        if resync:
            ema_rotvec.clear()
            resync_body_from_source(src_tail, fsrc_tail)
        frames, face_frames = body.window(
            first_frame, audio_snap=audio_snap, worn_snap=worn_snap, gesture_snap=gesture_snap,
            preset=settings[0],
        )
        window = rig_rotations(frames, first_frame, audio_snap, gesture_snap, settings, previous)
        shaped = None
        if face_frames is not None:
            shaped = face_frames.copy()
            for idx in range(len(shaped)):
                shaped[idx] *= body.audio.speech_envelope(
                    first_frame + idx, fade_in=5.0, fade_out=11.0, segments=audio_snap[0]
                )
        with lock:
            if not append_window_locked(frames, window, face_frames, shaped, first_frame, gen):
                needs_resync = True

    def prefetch_loop():
        nonlocal worker_error
        try:
            while True:
                with lock:
                    while not stop_worker and (base + len(made) > target_until):
                        cond.wait(timeout=0.05)
                    if stop_worker:
                        return
                generate_window()
        except Exception as exc:
            with lock:
                worker_error = exc
                cond.notify_all()

    # Warm up the first windows synchronously before signalling ready so playback starts smoothly.
    while base + len(made) <= target_until:
        generate_window()

    worker = threading.Thread(target=prefetch_loop, name="openani-prefetch", daemon=True)
    worker.start()

    send({
        "type": "ready",
        "version": 1,
        "garment_profile": True,
        "motion_context": True,
        "room_context": True,
        "speech_audio": True,
        "face": body.face_flow is not None,
        "gestures": body.gestures,
    })
    print(
        f"OpenANI-1 ready on {args.device}: {len(rig.joints)} joints, face={body.face_flow is not None}, gestures={len(body.gestures)}, style {args.style if args.style is not None else 'auto'}",
        file=sys.stderr,
        flush=True,
    )
    try:
        for line in sys.stdin:
            request = json.loads(line)
            kind = request.get("type")
            if kind == "stop":
                break
            if kind == "speech":
                wav_path = request.get("wav_path")
                start_ms = int(request.get("start_ms", 0))
                if wav_path:
                    try:
                        pcm = read_wav(Path(wav_path))
                        with lock:
                            req_start = max(int(round(start_ms * FPS / 1000.0)), (last_sample or 0) + 1)
                            actual_start = body.audio.add(req_start, pcm)
                            # Match the standing gesture lead and include the worker's in-flight window.
                            lead = 4 if preset == "weight-shift" else 9
                            affected = max(actual_start - (MEL_BEFORE // 2), (last_sample or 0) + lead)
                            if affected < base + len(made) + WINDOW:
                                rewind_future_locked(affected)
                        print(
                            f"OpenANI-1 speech queued: start_frame={actual_start}, dur={len(pcm)/RATE:.2f}s",
                            file=sys.stderr,
                            flush=True,
                        )
                    except Exception as exc:
                        print(f"OpenANI-1 speech load error: {exc}", file=sys.stderr, flush=True)
                    finally:
                        try:
                            if os.path.basename(wav_path).startswith("openani-speech-"):
                                os.unlink(wav_path)
                        except OSError:
                            pass
                continue
            if kind == "speech_clear":
                with lock:
                    body.audio.clear_after((last_sample or 0) + 1)
                    rewind_future_locked((last_sample or 0) + 4)
                continue
            if kind == "gesture":
                gname = request.get("name")
                start_ms = int(request.get("start_ms", 0))
                dur = float(request.get("duration_sec", 4.0))
                if gname:
                    actual = None
                    with lock:
                        req_start = max(int(round(start_ms * FPS / 1000.0)), (last_sample or 0) + 4)
                        actual = body.gestures_tl.add(gname, req_start, dur)
                        if actual is not None:
                            affected = max(actual - 6, (last_sample or 0) + 4)
                            if affected < base + len(made) + WINDOW:
                                rewind_future_locked(affected)
                    if actual is not None:
                        print(
                            f"OpenANI-1 gesture queued: name={gname}, start_frame={actual}, requested={dur:.2f}s",
                            file=sys.stderr,
                            flush=True,
                        )
                    else:
                        print(
                            f"OpenANI-1 gesture ignored (unknown): {gname}",
                            file=sys.stderr,
                            flush=True,
                        )
                continue
            if kind != "sample":
                continue
            state = request.get("state", {})
            selected = state.get("motion_preset")
            if selected not in ("calm", "lively", "weight-shift"):
                selected = None
            intensity = 1.0
            if selected is not None:
                intensity = {"Happy": 1.20, "Puzzled": 0.85, "Embarrassed": 0.72,
                             "Frustrated": 0.80, "Irritated": 1.10}.get(state.get("reaction"), 1.0)
                if state.get("contact") is not None or state.get("activity") != "Idle":
                    intensity = 0.65
            idle_wire = state.get("idle")
            idle_changed = isinstance(idle_wire, dict) and idle_wire != last_idle_wire
            if idle_changed:
                new_cfg = (
                    float(np.clip(idle_wire.get("torso_gain", 0.40), 0.0, 1.2)),
                    float(np.clip(idle_wire.get("arm_gain", 0.24), 0.0, 1.0)),
                    float(np.clip(idle_wire.get("hand_gain", 0.10), 0.0, 0.6)),
                    float(np.clip(idle_wire.get("smoothing", 0.25), 0.0, 1.0)),
                )
            rows = state.get("garment")
            garment_changed = rows is not None and rows != worn
            if garment_changed:
                profile = np.asarray(rows, dtype=np.float32)
                if profile.shape != (cloth.BANDS, 8) or not np.isfinite(profile).all():
                    raise ValueError("garment must contain 18 finite bands of 8 bounds")
                worn_desc = cloth.describe(torch.from_numpy(profile).to(body.device)[None])
            if idle_changed or garment_changed or selected != preset or intensity != expression:
                with lock:
                    preset, expression = selected, intensity
                    if idle_changed:
                        idle_cfg = new_cfg
                        last_idle_wire = dict(idle_wire)
                    if garment_changed:
                        body.worn = worn_desc
                        worn = rows
                    rewind_future_locked((last_sample or 0) + 6)
            at = request["time_ms"] * FPS / 1000.0
            with lock:
                if worker_error is not None:
                    raise worker_error
                # If the host paused or throttled for seconds, rebase the timeline instead of
                # synchronously diffusing dozens of missed windows and timing out.
                if made and int(at) > base + len(made) + 2 * FPS:
                    base = int(at) - len(made) + 1
                want_ahead = int(at + AHEAD * FPS) + WINDOW
                if want_ahead > target_until:
                    target_until = want_ahead
                    cond.notify_all()
                need_idx = int(at) + 1
                while (base + len(made) <= need_idx or len(made) < 2) and worker_error is None:
                    cond.wait(timeout=0.05)
                if worker_error is not None:
                    raise worker_error
                low = min(max(int(at) - base, 0), len(made) - 2)
                last_sample = base + low
                part = min(max(at - base - low, 0.0), 1.0)
                before_rot = made[low]
                after_rot = made[low + 1]
                if preset is not None:
                    roll = (1 - part) * pelvis_tilt(source[low]) + part * pelvis_tilt(source[low + 1]) - neutral_tilt
                    hem = any(name == "hem" and s <= at < e for name, s, e, _ in body.gestures_tl.items)
                f_pair = (face_made[low], face_made[low + 1]) if face_made and low + 1 < len(face_made) else None
            rotations = {}
            for name, before in before_rot.items():
                after = after_rot[name]
                mixed = (1 - part) * before + part * (after if np.dot(before, after) >= 0 else -after)
                mixed /= np.linalg.norm(mixed)
                rotations[name] = [round(float(v), 6) for v in mixed]
            pose = {"type": "pose", "time_ms": request["time_ms"], "rotations": rotations}
            if preset is not None:
                limit = {"calm": 0., "lively": 0.32, "weight-shift": 0.45}[preset]
                pose["support"] = limit * math.tanh(roll * 10.)
                pose["hem_contact"] = hem
            if state.get("room") or preset == "weight-shift":
                # The host also needs the gesture envelope for standing footwork outside the room.
                active = max(body.audio.speech_envelope(at), body.gestures_tl.envelope(at))
                pose["room_idle"] = round(1.0 - active, 4)
            face_dict = {}
            if f_pair is not None:
                f = (1.0 - part) * f_pair[0] + part * f_pair[1]
                face_dict = {
                    name: round(float(val), 4)
                    for name, val in zip(ARKIT_52, f)
                    if val > 0.003
                }
            if f_pair is not None or state.get("room"):
                # Blink even on installations without the optional face weights.
                blink = idle_blink(request["time_ms"] / 1000.0)
                if blink > 0.003:
                    face_dict["eyeBlinkLeft"] = round(max(face_dict.get("eyeBlinkLeft", 0.0), blink), 4)
                    face_dict["eyeBlinkRight"] = round(max(face_dict.get("eyeBlinkRight", 0.0), blink), 4)
                if face_dict:
                    pose["face"] = face_dict
            send(pose)
    finally:
        with lock:
            stop_worker = True
            cond.notify_all()
        worker.join(timeout=2.0)


if __name__ == "__main__":
    main()
