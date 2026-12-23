#!/usr/bin/env python3
"""Takes side by side in one video, to choose between them or to show before and after.

  compare.py a.mp4 b.mp4 [c.mp4] --out both.mp4 [--labels before after] [--slow-at 2.9:"frame skips"]

Each take is 640 wide. A shorter take holds its last frame. --slow-at replays
half a second around that moment at a quarter of the speed; words after a colon
are shown during the replay, to say what to look for. --zoom x,y,width adds a
close-up row, with thin guide lines so a small camera slip can be seen; a moment
may have its own: --slow-at "4.5@390,330,80:camera slips". --wave draws each
take's sound under it. The sound of the last take is used when there is no
--slow-at. Labels and words must be plain ASCII.
"""
import argparse

import cv2
import numpy as np

import cli
from video import RATE, Writer, has_sound, read_sound, read_video

WIDE = 640
WAVE = 80       # height of the sound strip
AROUND = 0.5    # seconds of sound shown on each side of now


def area(text):
    try:
        x, y, width = (int(v) for v in text.split(","))
        assert width >= 16
    except (ValueError, AssertionError):
        raise cli.InputError(f"zoom {text!r}: give x,y,width, for example 640,360,200")
    return x, y, width


def close_up(frame, zoom, height):
    x, y, width = zoom
    h, w = frame.shape[:2]
    width = min(width, w)
    tall = min(round(width * height / WIDE), h)
    left, top = int(np.clip(x - width / 2, 0, w - width)), int(np.clip(y - tall / 2, 0, h - tall))
    out = cv2.resize(frame[top:top + tall, left:left + width], (WIDE, height), interpolation=cv2.INTER_CUBIC)
    for i in (1, 2):  # fixed guides: a picture that slips moves against them
        cv2.line(out, (WIDE * i // 3, 0), (WIDE * i // 3, height), (0, 255, 255), 1)
        cv2.line(out, (0, height * i // 3), (WIDE, height * i // 3), (0, 255, 255), 1)
    return out


def wave(sound, t):
    strip = np.full((WAVE, WIDE, 3), 28, np.uint8)
    if sound is not None:
        first, step = int((t - AROUND) * RATE), int(2 * AROUND * RATE / WIDE)
        for column in range(WIDE):
            piece = sound[max(0, first + column * step):max(0, first + (column + 1) * step)]
            if len(piece):
                tall = int(min(1.0, float(np.abs(piece).max())) * (WAVE / 2 - 3))
                cv2.line(strip, (column, WAVE // 2 - tall), (column, WAVE // 2 + tall), (200, 200, 200), 1)
    cv2.line(strip, (WIDE // 2, 0), (WIDE // 2, WAVE), (0, 255, 255), 1)  # now
    return strip


def fitted(picture, text, x, baseline, scale, colour, room):
    """Text on a black box, made smaller until it fits. x None centres it."""
    def size():
        return cv2.getTextSize(text, cv2.FONT_HERSHEY_SIMPLEX, scale, 1 if scale < 0.5 else 2)[0]

    while scale > 0.3 and size()[0] > room:
        scale -= 0.05
    width, height = size()
    if x is None:
        x = max(16, (picture.shape[1] - width) // 2)
    cv2.rectangle(picture, (x - 8, baseline - height - 9), (x + width + 8, baseline + 9), (0, 0, 0), -1)
    cv2.putText(picture, text, (x, baseline), cv2.FONT_HERSHEY_SIMPLEX, scale, colour, 1 if scale < 0.5 else 2, cv2.LINE_AA)


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("videos", nargs="+")
    parser.add_argument("--out", required=True)
    parser.add_argument("--labels", nargs="+")
    parser.add_argument("--zoom", help="x,y,width of a close-up row")
    parser.add_argument("--wave", action="store_true", help="show the sound under each take")
    parser.add_argument("--slow-at", action="append", default=[], help="seconds, or seconds:what to look for")
    args = parser.parse_args()
    cli.new_file(args.out, *args.videos)
    if not 2 <= len(args.videos) <= 4:
        raise cli.InputError("give two to four videos")
    labels = args.labels or [chr(ord("A") + i) for i in range(len(args.videos))]
    if len(labels) != len(args.videos):
        raise cli.InputError("give one label for each video")
    if not all(name.isascii() for name in labels):
        raise cli.InputError("labels must be plain ASCII letters; other scripts cannot be drawn")
    usual = area(args.zoom) if args.zoom else None
    moments = []
    for text in args.slow_at:
        head, _, words = text.partition(":")
        at, _, own = head.partition("@")
        if not words.isascii():
            raise cli.InputError("--slow-at words must be plain ASCII letters")
        try:
            moments.append((float(at), words, area(own) if own else None))
        except ValueError:
            raise cli.InputError(f"--slow-at {text!r}: give seconds, for example 2.9 or 2.9:frame skips")
    takes = [read_video(path) for path in args.videos]
    sounds = [read_sound(path) if args.wave else None for path in args.videos]
    fps = takes[0][1]
    first = takes[0][0][0]
    height = round(WIDE * first.shape[0] / first.shape[1] / 2) * 2
    zoomed = usual or any(own for _, _, own in moments)
    centre = (first.shape[1] // 2, first.shape[0] // 2, first.shape[1] // 3)
    length = max(len(frames) / rate for frames, rate in takes)

    def panel(t, note="", words="", zoom=None):
        columns = []
        for (frames, rate), name, sound in zip(takes, labels, sounds):
            frame = frames[min(int(round(t * rate)), len(frames) - 1)]
            picture = np.zeros((height, WIDE, 3), np.uint8)
            h, w = frame.shape[:2]
            f = min(WIDE / w, height / h)
            small = cv2.resize(frame, (round(w * f), round(h * f)), interpolation=cv2.INTER_AREA)
            picture[:small.shape[0], :small.shape[1]] = small
            fitted(picture, name + note, 16, 33, 0.7, (255, 255, 255), WIDE - 32)
            parts = [picture]
            if zoomed:
                parts.append(close_up(frame, zoom or usual or centre, height))
            if args.wave:
                parts.append(wave(sound, t))
            column = np.vstack(parts)
            column[:, -2:] = 255
            columns.append(column)
        whole = np.hstack(columns)
        if words:  # once, across the bottom of the full pictures
            fitted(whole, words, None, height - 19, 0.8, (0, 255, 255),
                   whole.shape[1] - 32)
        return whole

    sound = None if args.slow_at or not has_sound(args.videos[-1]) else args.videos[-1]
    size = panel(0.0).shape
    with Writer(args.out, size[1], size[0], fps, audio=sound, crf=20) as video:
        for k in range(int(round(length * fps))):
            video.write(panel(k / fps))
        for at, words, own in moments:
            for k in range(int(round(max(0, at - 0.25) * fps)), int(round(min(length, at + 0.25) * fps))):
                picture = panel(k / fps, ", 1/4 speed", words, own)
                for _ in range(4):
                    video.write(picture)
    print(f"wrote {args.out}")


if __name__ == "__main__":
    cli.run(main)
