"""Retarget the unskinned Meditate FBX whose default pose is already seated.
uv run --with ufbx==0.0.5 --with scipy python tools/meditation_gesture.py INPUT OUTPUT
"""
import argparse
import json
from pathlib import Path

import numpy as np
from scipy.spatial.transform import Rotation
import ufbx


def unit(v):
    length = np.linalg.norm(v)
    if length < 1e-6:
        raise ValueError("Degenerate limb in Meditate")
    return v / length


def frame(x, y):
    x = unit(x)
    z = unit(np.cross(x, y))
    return Rotation.from_matrix(np.column_stack((x, np.cross(z, x), z)))


def bake(src, dst):
    scene = ufbx.load_file(str(src))
    stacks = list(scene.anim_stacks)
    take = next((s for s in stacks if s.name == "Meditate"), None)
    if take is None:
        raise ValueError("Expected the Meditate take")
    anim = take.anim
    duration = anim.time_end - anim.time_begin
    if not 0 < duration <= 60:
        raise ValueError("Invalid take duration")
    nodes = list(scene.nodes)
    times = np.linspace(0, duration, round(duration * 60) + 1).tolist()
    tracks = {}
    for t in times:
        p = {}
        world = {}
        for node in nodes:
            transform = node.evaluate_transform(anim, anim.time_begin + t)
            parent = world[node.parent.element_id] if node.parent else (np.zeros(3), Rotation.identity())
            name = node.name.split(":")[-1].removeprefix("mixamorig")
            p[name] = parent[0] + parent[1].apply(transform.translation)
            world[node.element_id] = p[name], parent[1] * Rotation.from_quat(transform.rotation)

        def track(name, orientation, parent):
            q = (parent.inv() * orientation).as_quat()
            values = tracks.setdefault(name, dict(times=times, values=[]))["values"]
            if values and np.dot(values[-1], q) < 0:
                q = -q
            values.append(q.round(7).tolist())

        # Work from limb directions and bend planes, independent of FBX bone roll.
        torso = frame(p["LeftArm"] - p["RightArm"], p["Neck"] - p["Hips"])
        track("spine", torso, Rotation.identity())
        head = frame(torso.apply([1, 0, 0]), p["HeadTop_End"] - p["Head"])
        track("head", head, torso)
        for side, sign in (("Left", 1), ("Right", -1)):
            key = side.lower()
            a, b, c = [p[side + n] for n in ("UpLeg", "Leg", "Foot")]
            axis = unit(np.cross(b - a, c - b))
            thigh = frame(axis, a - b)
            shin = frame(axis, b - c)
            track(key + "UpperLeg", thigh, Rotation.identity())
            track(key + "LowerLeg", shin, thigh)
            toe = p[side + "ToeBase"] - c
            flat = unit([toe[0], 0, toe[2]])
            track(key + "Foot", frame(np.cross([0, 1, 0], flat), [0, 1, 0]), shin)
            a, b, c = [p[side + n] for n in ("Arm", "ForeArm", "Hand")]
            normal = unit(np.cross(c - b, b - a)) * sign
            arm = frame(sign * (b - a), normal)
            forearm = frame(sign * (c - b), normal)
            forward = sign * (p[side + "HandMiddle1"] - c)
            across = p[side + "HandIndex1"] - p[side + "HandPinky1"]
            hand = frame(forward, np.cross(across, forward))
            # Distribute pronation along the forearm instead of twisting the wrist.
            x, _, _, w = (forearm.inv() * hand).as_quat()
            twist = Rotation.from_quat([x, 0, 0, w]).as_rotvec()
            forearm *= Rotation.from_rotvec(0.8 * twist)
            track(key + "UpperArm", arm, torso)
            track(key + "LowerArm", forearm, arm)
            track(key + "Hand", hand, forearm)
            for finger in ("Index", "Middle", "Ring", "Pinky"):
                joints = [p[side + "Hand" + finger + str(i)] for i in range(1, 5)]
                prev = hand
                for i, part in enumerate(("Proximal", "Intermediate", "Distal")):
                    direction = sign * (joints[i + 1] - joints[i])
                    axis = hand.apply([0, 0, 1])
                    segment = frame(direction, np.cross(axis, direction))
                    track(key + finger.replace("Pinky", "Little") + part, segment, prev)
                    prev = segment
    motion = dict(version=1, duration=duration, rotations=tracks)
    dst.write_text(json.dumps(motion, allow_nan=False, separators=(",", ":")), encoding="utf-8")
    print(dst, duration, len(tracks), len(times))


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("source", type=Path)
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    bake(args.source, args.output)
