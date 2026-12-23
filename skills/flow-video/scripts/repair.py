#!/usr/bin/env python3
"""Repair what take_check.py finds, then check the result.

  repair.py take.mp4 fixed.mp4 [--moving-camera] [--fill-jumps]

camera drift   every frame is moved back onto the first one; a thin edge is
               trimmed and the picture scaled back to size
frozen frame   replaced by the picture half way between its neighbours
sound pop      the few milliseconds around the click are bridged
jump           only with --fill-jumps, after you looked and saw a skipped frame:
               one frame is added (the take gets 1/fps longer)

Exit 0 when the result checks clean, 1 when something is left, 2 on bad input.
"""
import argparse
import tempfile
from pathlib import Path

import cv2
import numpy as np
import soundfile

import cli
import take_check
from inbetween import half_way
from video import RATE, Writer, read_sound, read_video

BRIDGE = 0.002  # seconds of sound replaced on each side of a click


def repair(frames, problems, shifts, sound, fill_jumps):
    frames = list(frames)
    done = []
    kinds = {kind for _, kind, _ in problems}
    if "camera moved" in kinds:
        height, width = frames[0].shape[:2]
        margin = int(np.ceil(np.abs(shifts).max())) + 1
        if margin * 10 > min(height, width):
            raise cli.InputError(f"the camera moved {margin} px; that is a moving shot (--moving-camera) or a take to redo")
        for i, frame in enumerate(frames):
            back = np.float32([[1, 0, -shifts[i][0]], [0, 1, -shifts[i][1]]])
            moved = cv2.warpAffine(frame, back, (width, height), borderMode=cv2.BORDER_REPLICATE)
            cut = moved[margin:height - margin, margin:width - margin]
            frames[i] = cv2.resize(cut, (width, height), interpolation=cv2.INTER_CUBIC)
        done.append(f"held the camera still (trimmed {margin} px at each edge)")
    frozen = sorted(i for i, kind, _ in problems if kind == "frozen frame")
    for i in frozen:
        if i + 1 < len(frames) and i - 1 not in frozen and i + 1 not in frozen:
            frames[i] = half_way(frames[i - 1], frames[i + 1])
            done.append(f"rebuilt frozen frame {i}")
    if fill_jumps:
        for i in sorted((i for i, kind, _ in problems if kind == "jump"), reverse=True):
            frames.insert(i, half_way(frames[i - 1], frames[i]))
            done.append(f"added a frame before frame {i}")
    for t, kind, _ in problems:
        if kind == "sound pop":
            a, b = max(0, int((t - BRIDGE) * RATE)), min(len(sound) - 1, int((t + BRIDGE) * RATE))
            sound[a:b] = np.linspace(sound[a], sound[b], b - a)
            done.append(f"bridged the click at {t:.3f} s")
    return frames, done


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("take")
    parser.add_argument("out")
    parser.add_argument("--moving-camera", action="store_true")
    parser.add_argument("--fill-jumps", action="store_true")
    args = parser.parse_args()
    cli.new_file(args.out, args.take)
    frames, fps = read_video(args.take, least=10)
    sound = read_sound(args.take)
    problems, shifts = take_check.check(frames, args.moving_camera, sound)
    fixed, done = repair(frames, problems, shifts, sound, args.fill_jumps)
    for line in done or ["nothing to repair"]:
        print(line)
    height, width = fixed[0].shape[:2]
    with tempfile.TemporaryDirectory() as folder:
        wav = None
        if sound is not None:
            wav = Path(folder) / "sound.wav"
            soundfile.write(wav, sound, RATE)
        with Writer(args.out, width, height, fps, audio=wav, crf=14) as video:
            for frame in fixed:
                video.write(frame)
    print(f"wrote {args.out}\nchecking it:")
    result, fps = read_video(args.out)
    return take_check.report(result, fps, args.moving_camera, read_sound(args.out))


if __name__ == "__main__":
    cli.run(main)
