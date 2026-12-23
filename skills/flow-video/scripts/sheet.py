#!/usr/bin/env python3
"""Look closely before you decide: a contact sheet of a take, or zoomed frames around a moment.

  sheet.py take.mp4 --out sheet.png                     12 frames spread over the take
  sheet.py take.mp4 --out z.png --at 3.2                the frames around 3.2 seconds
  sheet.py before.mp4 after.mp4 --out z.png --at 80f --centre 640,360 --width 300

--at takes seconds, or a frame number ending in f, and can be repeated. With more
than one video each gets its own row, in the order given, named by --labels (the
file names if you give none). When the videos are not the same length, give one
moment for each: --at 79f,80f
"""
import argparse
from pathlib import Path

import cv2
import numpy as np

import cli
from video import read_video, save_image

TILE = 320


def tile(frame, centre=None, width=None, label=""):
    if centre:
        width = min(width or frame.shape[1] // 4, frame.shape[1])
        height = min(width * 3 // 4, frame.shape[0])
        x = int(np.clip(centre[0] - width / 2, 0, frame.shape[1] - width))
        y = int(np.clip(centre[1] - height / 2, 0, frame.shape[0] - height))
        frame = frame[y:y + height, x:x + width]
    out = cv2.resize(frame, (TILE, max(1, round(TILE * frame.shape[0] / frame.shape[1]))),
                     interpolation=cv2.INTER_CUBIC if frame.shape[1] < TILE else cv2.INTER_AREA)
    cv2.putText(out, label, (8, out.shape[0] - 10), 0, 0.6, (0, 0, 0), 4, cv2.LINE_AA)
    cv2.putText(out, label, (8, out.shape[0] - 10), 0, 0.6, (0, 255, 255), 1, cv2.LINE_AA)
    return out


def name(picture, label):
    """A row's name, top left of its first tile."""
    (width, height), _ = cv2.getTextSize(label, cv2.FONT_HERSHEY_SIMPLEX, 0.6, 2)
    cv2.rectangle(picture, (0, 0), (width + 14, height + 14), (0, 0, 0), -1)
    cv2.putText(picture, label, (7, height + 7), cv2.FONT_HERSHEY_SIMPLEX, 0.6, (255, 255, 255), 2, cv2.LINE_AA)


def moment(text, fps):
    try:
        return int(text[:-1]) if text.endswith("f") else round(float(text) * fps)
    except ValueError:
        raise cli.InputError(f"--at {text!r}: give seconds (3.2) or a frame (80f)")


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("videos", nargs="+")
    parser.add_argument("--out", required=True)
    parser.add_argument("--at", action="append", default=[])
    parser.add_argument("--labels", nargs="+", help="a name for each video")
    parser.add_argument("--span", type=int, default=3, help="frames before and after each moment")
    parser.add_argument("--centre", help="x,y of what to zoom into")
    parser.add_argument("--width", type=int, help="width in pixels of the zoomed area")
    args = parser.parse_args()
    cli.new_file(args.out, *args.videos)
    if args.span < 0 or (args.width is not None and args.width < 8):
        raise cli.InputError("--span cannot be negative and --width must be at least 8")
    centre = None
    if args.centre:
        try:
            centre = [float(v) for v in args.centre.split(",", 1)]
            assert len(centre) == 2
        except (ValueError, AssertionError):
            raise cli.InputError("--centre takes two numbers, for example 640,360")
    labels = args.labels or [Path(path).stem for path in args.videos]
    if len(labels) != len(args.videos) or not all(name.isascii() for name in labels):
        raise cli.InputError("give one label for each video, in plain ASCII letters")
    videos = [read_video(path) for path in args.videos]
    rows = []
    if not args.at:
        for (frames, fps), label in zip(videos, labels):
            picks = np.linspace(0, len(frames) - 1, 12).round().astype(int)
            tiles = [tile(frames[k], centre, args.width, f"{k / fps:.2f}s f{k}") for k in picks]
            name(tiles[0], label)
            rows += [np.hstack(tiles[i:i + 4]) for i in (0, 4, 8)]
            rows.append(np.full((8, rows[-1].shape[1], 3), 255, np.uint8))
    for text in args.at:
        each = text.split(",")
        if len(each) not in (1, len(videos)):
            raise cli.InputError(f"--at {text}: give one moment, or one for each video")
        for i, ((frames, fps), label) in enumerate(zip(videos, labels)):
            at = moment(each[i % len(each)], fps)
            if not 0 <= at < len(frames):
                raise cli.InputError(f"--at {text}: outside the take, which has {len(frames)} frames")
            row = []
            for k in range(at - args.span, at + args.span + 1):
                frame = frames[min(max(k, 0), len(frames) - 1)]
                row.append(tile(frame, centre, args.width, f"f{k}{' *' if k == at else ''}"))
            name(row[0], label)
            rows.append(np.hstack(row))
        rows.append(np.full((8, rows[-1].shape[1], 3), 255, np.uint8))
    save_image(args.out, np.vstack(rows))
    print(f"wrote {args.out}")


if __name__ == "__main__":
    cli.run(main)
