#!/usr/bin/env python3
"""Check a take before you keep it: camera drift, frozen frames, jumping frames, sound pops.

  take_check.py take.mp4                    the camera was asked to stay still
  take_check.py take.mp4 --moving-camera    the camera was asked to move

Exit 0 when clean, 1 when something is flagged, 2 when the file cannot be read.
A camera that drifted and a frozen frame are faults. A jump only asks you to
look: a skipped frame and a very fast movement can look the same. With
--moving-camera the camera's movement is not judged at all; frozen frames, jumps
and pops still are. It does not judge the acting: look at the take (sheet.py).
The thresholds are written for a picture 1280 on its long side.
"""
import argparse

import cv2
import numpy as np

import cli
from video import RATE, read_sound, read_video, scale_of

DRIFT_PX = 0.6      # camera shift from the first frame that counts
CHANGE = 12         # grey levels a pixel must change to count (grain stays below)
FROZEN = 0.0002     # under this share of changed pixels, two frames are the same picture
JUMP_RATIO = 1.6    # movement this many times the usual around it is a jump
SPIKE_RATIO = 1.5   # ... and this many times both frames beside it (a swing builds up, a drop does not)
JUMP_FLOOR = 1.5    # ... if it is also this many pixels more (on a half size picture)
POP_STEP = 0.2      # a click bends the wave this sharply (full scale is 1)
POP_ALONE = 12      # ... this many times more sharply than the 20 ms before and after it
POP_RINGS = 0.25    # ... and the sound right after stays under this share of it (a hit rings on, a click does not)


def drift(greys):
    """(x, y) shift of the still parts against the first frame, per frame; None if there are none."""
    height, width = greys[0].shape
    rows, columns = 4, 8
    th, tw = height // rows, width // columns
    window = cv2.createHanningWindow((tw, th), cv2.CV_32F)

    def edges(g):
        return cv2.Laplacian(cv2.GaussianBlur(g.astype(np.float32), (0, 0), 1), cv2.CV_32F)

    first = edges(greys[0])
    tiles = [np.s_[r * th:(r + 1) * th, c * tw:(c + 1) * tw] for r in range(rows) for c in range(columns)]
    tiles = [a for a in tiles if first[a].std() > 2.5]
    pieces = [np.ascontiguousarray(first[a]) for a in tiles]  # solid blocks: OpenCV 4 misreads sliced views
    if len(tiles) < 3:
        return None
    shifts = np.zeros((len(greys), 2))
    for i in range(1, len(greys)):
        current = edges(greys[i])
        # fresh copies each time: OpenCV 4 writes the window into what it is given
        found = [cv2.phaseCorrelate(p.copy(), current[a].copy(), window.copy()) for p, a in zip(pieces, tiles)]
        good = [shift for shift, response in found if response > 0.15]
        if good:
            shifts[i] = np.median(np.array(good), axis=0)
    return shifts


def movement(frames):
    """How far the large moving things travel between consecutive frames (half size pixels)."""
    s = scale_of(frames[0])
    half = (int(frames[0].shape[1] / s / 2), int(frames[0].shape[0] / s / 2))
    small = [cv2.cvtColor(cv2.resize(f, half, interpolation=cv2.INTER_AREA), cv2.COLOR_BGR2GRAY) for f in frames]
    still = np.median(np.stack(small[::max(1, len(small) // 33)]), axis=0).astype(np.uint8)
    estimator = cv2.DISOpticalFlow_create(cv2.DISOPTICAL_FLOW_PRESET_MEDIUM)
    speeds = np.zeros(len(frames))
    for i in range(1, len(frames)):
        mask = (cv2.absdiff(small[i], still) > 25).astype(np.uint8)
        mask = cv2.morphologyEx(mask, cv2.MORPH_OPEN, np.ones((7, 7), np.uint8))  # drops small specks
        if mask.sum() < 50:
            continue
        flow = estimator.calc(small[i], small[i - 1], None)
        speeds[i] = np.percentile(np.hypot(flow[..., 0], flow[..., 1])[mask > 0], 75)
    return speeds


def pops(sound):
    """Times in seconds of isolated clicks."""
    channels = sound.reshape(len(sound), -1)  # a click may sit in one channel only
    bend = np.zeros(len(channels))
    bend[2:] = np.abs(channels[2:] - 2 * channels[1:-1] + channels[:-2]).max(axis=1)
    level = np.abs(channels).max(axis=1)
    near, far = int(0.003 * RATE), int(0.023 * RATE)
    found, last = [], -RATE
    for n in np.flatnonzero(bend > POP_STEP):
        if n - last < far:
            continue
        peak = n + int(np.argmax(bend[n:n + near]))
        around = [bend[max(0, peak - far):max(0, peak - near)], bend[peak + near:peak + far]]
        usual = max([float(np.sqrt(np.mean(a ** 2))) for a in around if len(a)] + [0.002])
        loud = level[max(0, peak - near // 3):peak + near // 3].max()
        after = level[peak + near:peak + far]
        if bend[peak] > POP_ALONE * usual and (not len(after) or after.max() < POP_RINGS * loud):
            found.append(peak / RATE)
        last = peak
    return found


def check(frames, moving_camera=False, sound=None):
    """(problems as (frame or time, kind, detail), camera shifts in pixels of the video or None)."""
    s = scale_of(frames[0])
    greys = [cv2.cvtColor(f, cv2.COLOR_BGR2GRAY) for f in frames]
    problems = []
    shifts = None if moving_camera else drift(greys)
    moved = np.zeros(len(frames), bool)
    if shifts is not None:
        moved = np.hypot(*shifts.T) / s > DRIFT_PX
    for i in range(1, len(frames)):
        if moved[i] and not moved[i - 1]:
            problems.append((i, "camera moved", f"{np.hypot(*shifts[i]):.1f} px from the first frame"))
    changed = [1.0] + [float((cv2.absdiff(greys[i], greys[i - 1]) > CHANGE).mean()) for i in range(1, len(greys))]
    frozen = np.array(changed) < FROZEN
    for i in np.flatnonzero(frozen):
        problems.append((int(i), "frozen frame", "same picture as the frame before"))
    speeds = movement(frames)
    for i in range(1, len(frames)):
        around = [speeds[j] for j in range(max(1, i - 4), min(len(frames), i + 5)) if j != i and not frozen[j]]
        # the frame after a frozen one moves twice as far; that is the same fault
        if frozen[i] or frozen[i - 1] or moved[i] != moved[i - 1] or len(around) < 3:
            continue
        expected = float(np.median(around))
        beside = max(speeds[i - 1], speeds[i + 1] if i + 1 < len(frames) else 0)
        if (speeds[i] > JUMP_RATIO * expected and speeds[i] - expected > JUMP_FLOOR
                and speeds[i] > SPIKE_RATIO * beside):
            problems.append((i, "jump", f"moves {speeds[i]:.1f} px where its neighbours move {expected:.1f}"))
    for t in pops(sound) if sound is not None else []:
        problems.append((t, "sound pop", "an isolated click"))
    return problems, shifts


def report(frames, fps, moving_camera, sound):
    problems, shifts = check(frames, moving_camera, sound)
    print(f"{len(frames)} frames at {fps:g} fps, sound: {'none' if sound is None else 'yes'}")
    if moving_camera:
        print("camera drift: not judged, the camera was meant to move")
    elif shifts is None:
        print("camera drift: COULD NOT JUDGE, too little still detail; look for yourself")
    else:
        print(f"camera drift: {np.hypot(*shifts.T).max():.2f} px at most")
    for where, kind, detail in problems:
        if kind == "sound pop":
            print(f"{kind:13} at {where:6.3f} s: {detail}")
        else:
            print(f"{kind:13} at {where / fps:6.3f} s (frame {where}): {detail}")
    if any(kind != "jump" for _, kind, _ in problems):
        print("FAULTS: repair.py can fix some of these; otherwise take another result")
    elif problems:
        print("LOOK: a jump is a skipped frame or a very fast movement; watch those moments before deciding")
    unjudged = shifts is None and not moving_camera
    if unjudged:
        print("NOT CHECKED: the camera drift could not be judged, so this is not a pass")
    elif not problems:
        print("clean")
    return 1 if problems or unjudged else 0


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("take")
    parser.add_argument("--moving-camera", action="store_true", help="the camera was asked to move")
    args = parser.parse_args()
    frames, fps = read_video(args.take, least=10)
    return report(frames, fps, args.moving_camera, read_sound(args.take))


if __name__ == "__main__":
    cli.run(main)
