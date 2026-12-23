#!/usr/bin/env python3
"""A side by side video: the take as it was, and with the simulated ball.

  before_after.py clip.json out_dir before_after.mp4

The whole frame is on top, a close-up of the next contact below. It plays once at
full speed, then each contact again at a quarter of the speed.
"""
import _path  # noqa: F401  (finds cli.py and video.py in ../scripts)
import argparse
from pathlib import Path

import cv2
import numpy as np

import cli
import clipfile
from video import Writer, need_ffmpeg

SLOW = 4
BEFORE_CONTACT, AFTER_CONTACT = 8, 9


def close_up(frame, contact):
    s = clipfile.scale_of(frame)
    w = int((320 if contact["sign"] > 0 else 220) * s)
    h = w * 9 // 16
    x = int(np.clip(contact["racket"][0] - w / 2, 0, frame.shape[1] - w))
    y = int(np.clip(contact["racket"][1] - h / 2, 0, frame.shape[0] - h))
    return cv2.resize(frame[y:y + h, x:x + w], (640, 360), interpolation=cv2.INTER_CUBIC)


def label(picture, text, colour):
    (width, _), _ = cv2.getTextSize(text, cv2.FONT_HERSHEY_SIMPLEX, 0.8, 2)
    cv2.rectangle(picture, (10, 10), (26 + width, 48), (0, 0, 0), -1)
    cv2.putText(picture, text, (18, 37), cv2.FONT_HERSHEY_SIMPLEX, 0.8, colour, 2, cv2.LINE_AA)


def panel(source, result, contact, speed):
    columns = []
    for frame, name, colour in ((source, "BEFORE: generated ball", (90, 90, 255)),
                                (result, "AFTER: simulated ball", (110, 235, 120))):
        whole = cv2.resize(frame, (640, 360), interpolation=cv2.INTER_AREA)
        zoom = close_up(frame, contact)
        label(whole, name, colour)
        label(zoom, f"contact close-up, {speed}", (255, 255, 255))
        columns.append(np.vstack([whole, zoom]))
    picture = np.hstack(columns)
    picture[:, 638:642] = 255
    return picture


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("clip")
    parser.add_argument("out_dir", help="the folder composite.py wrote")
    parser.add_argument("video")
    args = parser.parse_args()
    need_ffmpeg()
    clip = clipfile.Clip(args.clip)
    frames = clip.read_frames()
    folder = Path(args.out_dir) / "frames"
    if not (folder / f"{clip.count - 1:04d}.png").is_file():
        raise cli.InputError(f"no composited frames in {folder}; run composite.py first")

    def result(k):
        return cv2.imread(str(folder / f"{k:04d}.png"))

    with Writer(args.video, 1280, 720, clip.fps, crf=20) as video:
        for k in range(clip.count):
            upcoming = [c for c in clip.contacts if c["frame"] - clip.first + AFTER_CONTACT >= k]
            contact = upcoming[0] if upcoming else clip.contacts[-1]
            video.write(panel(frames[k], result(k), contact, "full speed"))
        for contact in clip.contacts:
            at = contact["frame"] - clip.first
            for k in range(max(0, at - BEFORE_CONTACT), min(clip.count, at + AFTER_CONTACT)):
                picture = panel(frames[k], result(k), contact, "1/4 speed")
                for _ in range(SLOW):
                    video.write(picture)
    print(f"wrote {args.video}")


if __name__ == "__main__":
    cli.run(main)
