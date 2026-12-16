"""Bake a Mixamo T-pose FBX into OpenANImates motion v1.
Run with uv run --with ufbx==0.0.5 python tools/mixamo_gesture.py Angry.fbx
Add --dance and specify an output file for full-body clips.
"""
import argparse
import json
import math
import os
from pathlib import Path
import ufbx as u


def inverse(q):
    return u.Quat(-q.x, -q.y, -q.z, q.w)


def bake(src, dst, dance=False, yaw=0., mirror=False):
    scene = u.load_file(str(src))
    stacks = list(scene.anim_stacks)
    anim = next(s.anim for s in stacks if s.name == "mixamo.com")
    nodes = list(scene.nodes)
    bones = {n.name.split(":")[-1]: n for n in nodes}
    names = {"Spine": "spine", "Spine1": "chest", "Neck": "neck", "Head": "head"}
    for side in ("Left", "Right"):
        for key, part in zip(("Shoulder", "Arm", "ForeArm", "Hand"),
                             ("Shoulder", "UpperArm", "LowerArm", "Hand")):
            names[side + key] = side.lower() + part
        for finger in ("Thumb", "Index", "Middle", "Ring", "Pinky"):
            for i, part in enumerate(("Proximal", "Intermediate", "Distal"), 1):
                key = side + "Hand" + finger + str(i)
                if key in bones:
                    names[key] = side.lower() + finger.replace("Pinky", "Little") + part
    if dance:
        names["Hips"] = "hips"
        for side in ("Left", "Right"):
            for key, part in zip(("UpLeg", "Leg", "Foot", "ToeBase"),
                                 ("UpperLeg", "LowerLeg", "Foot", "Toes")):
                names[side + key] = side.lower() + part
        origin = bones["Hips"].node_to_world.c3
        height = origin.y - bones["RightFoot"].node_to_world.c3.y
        if height <= 0:
            raise ValueError("Expected Y-up Mixamo bind pose")
        positions = []

    def mul(a, b):
        x, y, z, w = a
        i, j, k, r = b
        return u.Quat(w*i+x*r+y*k-z*j, w*j+y*r+z*i-x*k,
                      w*k+z*r+x*j-y*i, w*r-x*i-y*j-z*k)

    rest = {}
    for n in nodes:
        parent = rest[n.parent.element_id] if n.parent else u.identity_quat
        rest[n.element_id] = mul(parent, n.local_transform.rotation)
    duration = anim.time_end - anim.time_begin
    count = math.ceil(duration * 60)
    times = [round(i * duration / count, 7) for i in range(count + 1)]
    tracks = {name: dict(times=times, values=[]) for name in names.values()}
    for t in times:
        if dance:
            position = bones["Hips"].evaluate_transform(anim, anim.time_begin + t).translation
            positions.append([round((x-y)/height, 7) for x, y in zip(position, origin)])

        def delta(name):
            n = bones[name]
            return mul(mul(rest[n.parent.element_id], n.evaluate_transform(anim, anim.time_begin + t).rotation),
                       inverse(rest[n.element_id]))
        for source, target in names.items():
            q = delta(source)
            # Keep feet planted. Fold pelvis rotation into the spine, and
            # collapse Mixamo's extra spine segment for rigs without upperChest.
            if source == "Hips" and yaw:
                angle = math.radians(yaw) / 2
                q = mul(u.Quat(0, math.sin(angle), 0, math.cos(angle)), q)
            if source == "Spine" and not dance:
                q = mul(delta("Hips"), q)
            if source == "Spine1":
                q = mul(q, delta("Spine2"))
            if mirror:
                # Reflect in the sagittal plane after orienting the pose.
                q = u.Quat(q.x, -q.y, -q.z, q.w)
                if target.startswith("left"):
                    target = "right" + target[4:]
                elif target.startswith("right"):
                    target = "left" + target[5:]
            tracks[target]["values"].append([round(x, 6) for x in q])
    motion = dict(version=1, duration=duration, rotations=tracks)
    if dance:
        if mirror:
            for v in positions:
                v[0] = -v[0]
        motion.update(hips=dict(times=times, values=positions), foot_ik=1.0)
    data = json.dumps(motion,
                      allow_nan=False, separators=(",", ":"))
    dst.parent.mkdir(exist_ok=True, parents=True)
    dst.write_text(data, encoding="utf-8")
    print(dst, duration, len(tracks), len(times))


if __name__ == "__main__":
    default = Path(os.environ.get("LOCALAPPDATA", ".")) / "OpenANImates/gestures/angry.json"
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("source", type=Path)
    parser.add_argument("output", type=Path, nargs="?")
    parser.add_argument("--mirror", action="store_true", help="Mirror a symmetric humanoid pose")
    parser.add_argument("--pose-yaw", type=float, default=0., help="Correct facing of static poses in degrees")
    parser.add_argument("--dance", action="store_true")
    args = parser.parse_args()
    if args.dance and not args.output:
        parser.error("Dance mode requires an output path")
    bake(args.source, args.output or default, args.dance, args.pose_yaw, args.mirror)
