#!/usr/bin/env python3
"""Zoomed frames around every contact, to look at before calling a take or a composite good.

  contact_sheet.py clip.json sheet.png [--frames out/frames] [--span 3]

Each row is one contact, from span frames before to span after, cut around the
racket. With --frames a second row shows the composited frames under the source.
"""
import _path  # noqa: F401  (finds cli.py and video.py in ../scripts)
import argparse
from pathlib import Path

import cv2
import numpy as np

import cli
import clipfile
from sheet import name
from video import save_image


def crop(frame, centre, width, size=(400, 300)):
    h = width * 3 // 4
    x = int(np.clip(centre[0] - width / 2, 0, frame.shape[1] - width))
    y = int(np.clip(centre[1] - h / 2, 0, frame.shape[0] - h))
    return cv2.resize(frame[y:y + h, x:x + width], size, interpolation=cv2.INTER_CUBIC)


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("clip")
    parser.add_argument("sheet")
    parser.add_argument("--frames", help="composited frames folder from composite.py")
    parser.add_argument("--span", type=int, default=3)
    args = parser.parse_args()
    if args.span < 0:
        raise cli.InputError("--span cannot be negative")
    cli.new_file(args.sheet, args.clip)
    clip = clipfile.Clip(args.clip)
    frames = clip.read_frames()
    if args.frames and not (Path(args.frames) / "0000.png").is_file():
        raise cli.InputError(f"no composited frames in {args.frames}; run composite.py first")
    s = clipfile.scale_of(frames[0])
    rows = []
    for c in clip.contacts:
        width = int((300 if c["sign"] > 0 else 140) * s)
        source, result = [], []
        for offset in range(-args.span, args.span + 1):
            k = c["frame"] + offset - clip.first
            inside = 0 <= k < len(frames)
            blank = np.zeros((300, 400, 3), np.uint8)
            tile = crop(frames[k], c["racket"], width) if inside else blank
            cv2.putText(tile, f"{c['frame'] + offset}{' *' if offset == 0 else ''}", (8, 290), 0, 0.7,
                        (0, 255, 255), 2)
            source.append(tile)
            if args.frames:
                picture = cv2.imread(str(Path(args.frames) / f"{k:04d}.png")) if inside else None
                result.append(crop(picture, c["racket"], width) if picture is not None else blank)
        if args.frames:
            name(source[0], "source")
            name(result[0], "composite")
        rows.append(np.hstack(source))
        if args.frames:
            rows.append(np.hstack(result))
            rows.append(np.full((8, rows[-1].shape[1], 3), 255, np.uint8))
    save_image(args.sheet, np.vstack(rows))
    print(f"wrote {args.sheet}: {len(clip.contacts)} contacts, frames -{args.span} to +{args.span}"
          + (", source above composite" if args.frames else ""))


if __name__ == "__main__":
    cli.run(main)
