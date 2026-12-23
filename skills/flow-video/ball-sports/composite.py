#!/usr/bin/env python3
"""Replace the generated ball of a take with the simulated one.

  composite.py clip.json out_dir

Writes out_dir/frames (with the new ball), out_dir/clean (ball removed),
out_dir/front (what hides the ball), out_dir/ball.json and out_dir/composite.mp4.
The output has exactly as many frames as the range in clip.json, and pixels away
from the old and new ball are the source pixels, unchanged.
"""
import _path  # noqa: F401  (finds cli.py and video.py in ../scripts)
import argparse
import json
from pathlib import Path

import cv2
import numpy as np

import ball
import cli
import clipfile
import flight as flight_mod
from video import Writer, need_ffmpeg

FAST = [cv2.IMWRITE_PNG_COMPRESSION, 1]


def racket_near(clip, source_frame, s):
    """(u, v, radius) when this frame is close to a contact, else None."""
    for c in clip.contacts:
        if -2 <= source_frame - c["frame"] <= 3:
            return (*c["racket"], (95 if c["sign"] > 0 else 48)), c["sign"]
    return None, 0


def compose(frame, plate, camera, path, racket, sign):
    """One frame: (result, ball free picture, occluder, changed mask)."""
    erased = ball.erase(frame, plate, racket)
    removed = (erased != frame).any(2)
    front = ball.occluder(erased, plate, camera, racket if sign > 0 else None)
    drawn, added = ball.draw(erased, camera, path, front)
    changed = removed | added
    result = np.where(changed[..., None], drawn, frame)
    return result, erased, front, changed


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("clip")
    parser.add_argument("out_dir")
    args = parser.parse_args()
    need_ffmpeg()
    clip = clipfile.Clip(args.clip)
    frames = clip.read_frames()
    camera, plate, flight = flight_mod.build(clip, frames)
    flight_mod.report(flight)
    out = Path(args.out_dir)
    for name in ("frames", "clean", "front"):
        (out / name).mkdir(parents=True, exist_ok=True)
        for old in (out / name).glob("*.png"):
            old.unlink()
    cv2.imwrite(str(out / "plate.png"), plate)
    height, width = frames[0].shape[:2]
    positions = []
    with Writer(out / "composite.mp4", width, height, clip.fps) as video:
        for k, frame in enumerate(frames):
            t = k / clip.fps
            racket, sign = racket_near(clip, k + clip.first, clipfile.scale_of(frame))
            result, clean, front, _ = compose(frame, plate, camera, ball.exposure(flight, t, clip.fps), racket, sign)
            cv2.imwrite(str(out / "frames" / f"{k:04d}.png"), result, FAST)
            cv2.imwrite(str(out / "clean" / f"{k:04d}.png"), clean, FAST)
            cv2.imwrite(str(out / "front" / f"{k:04d}.png"), front * 255, FAST)
            video.write(result)
            positions.append(camera.project(flight.at(t))[0].round(2).tolist())
    (out / "ball.json").write_text(json.dumps({"fps": clip.fps, "image": positions}))
    print(f"wrote {len(frames)} frames to {out}/frames and {out}/composite.mp4")


if __name__ == "__main__":
    cli.run(main)
