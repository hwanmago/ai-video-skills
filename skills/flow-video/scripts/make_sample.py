#!/usr/bin/env python3
"""Draw a small kitchen scene with sound, and the same take with four planted faults.

  make_sample.py [out_dir]      default: out/sample

clean.mp4: a hand stirs a bowl, steam rises, a spoon taps the rim once a second.
take.mp4:  the same, with one frame dropped (at 1.5 s), one frame frozen (3.3 s),
           the camera 3 px off from 4.5 s on, and a click in the sound (2.5 s).
Everything is drawn by this script; nothing comes from a video model.
"""
import argparse
import tempfile
from pathlib import Path

import cv2
import numpy as np
import soundfile

import cli
from video import RATE, Writer

WIDTH, HEIGHT, FPS, FRAMES = 1280, 720, 24, 144
DROPPED, FROZEN, SHIFT_FROM, SHIFT_PX, POP_AT = 36, 80, 108, 3, 2.5
TAPS = (0.5, 1.5, 2.0, 3.0, 4.0, 5.0)


def backdrop():
    """A tiled wall, a window, shelves and a wooden counter: plenty of still detail."""
    rng = np.random.default_rng(7)
    picture = np.full((HEIGHT, WIDTH, 3), (196, 208, 214), np.uint8)
    for y in range(0, 470, 78):
        for x in range(-40 * (y // 78 % 2), WIDTH, 156):
            shade = int(rng.integers(-9, 9))
            cv2.rectangle(picture, (x + 3, y + 3), (x + 153, y + 75), (188 + shade, 202 + shade, 210 + shade), -1)
    cv2.rectangle(picture, (90, 70), (390, 330), (70, 82, 96), -1)
    cv2.rectangle(picture, (106, 86), (374, 314), (226, 190, 150), -1)
    for x in (195, 285):
        cv2.line(picture, (x, 86), (x, 314), (70, 82, 96), 9)
    cv2.rectangle(picture, (880, 190), (1200, 206), (60, 96, 140), -1)
    for x, height, colour in ((905, 92, (80, 120, 70)), (985, 60, (60, 70, 170)), (1060, 112, (150, 110, 60)),
                              (1135, 74, (70, 160, 200))):
        cv2.rectangle(picture, (x, 190 - height), (x + 48, 190), colour, -1)
        cv2.rectangle(picture, (x + 10, 190 - height - 14), (x + 38, 190 - height), (50, 50, 60), -1)
    cv2.rectangle(picture, (0, 470), (WIDTH, HEIGHT), (92, 138, 182), -1)
    for _ in range(420):
        x, y, long = int(rng.integers(0, WIDTH)), int(rng.integers(474, HEIGHT)), int(rng.integers(30, 190))
        tone = int(rng.integers(-18, 14))
        cv2.line(picture, (x, y), (x + long, y), (86 + tone, 132 + tone, 176 + tone), 2, cv2.LINE_AA)
    return picture


def frame(still, k, rng):
    t = k / FPS
    picture = still.copy()
    bowl = (640, 540)
    cv2.ellipse(picture, (bowl[0] + 14, 628), (250, 52), 0, 0, 360, (62, 96, 132), -1, cv2.LINE_AA)
    cv2.ellipse(picture, bowl, (232, 126), 0, 0, 180, (170, 120, 70), -1, cv2.LINE_AA)
    cv2.ellipse(picture, bowl, (232, 74), 0, 0, 360, (206, 164, 112), -1, cv2.LINE_AA)
    cv2.ellipse(picture, bowl, (206, 58), 0, 0, 360, (66, 150, 232), -1, cv2.LINE_AA)
    angle = 2 * np.pi * t / 2.0  # one turn every two seconds, at a steady speed
    spoon = np.array([bowl[0] + 120 * np.cos(angle), bowl[1] + 30 * np.sin(angle)])
    for r in (26, 48, 70):
        cv2.ellipse(picture, (int(spoon[0]), int(spoon[1])), (r, r // 4), 0, 0, 360, (90, 176, 244), 2, cv2.LINE_AA)
    hand = spoon + (150, -190)
    point = lambda p: (int(round(p[0] * 16)), int(round(p[1] * 16)))
    cv2.line(picture, point(spoon), point(hand), (168, 168, 178), 20, cv2.LINE_AA, 4)
    cv2.line(picture, point(hand + (40, -30)), point(hand + (360, -250)), (96, 62, 48), 112, cv2.LINE_AA, 4)
    cv2.circle(picture, point(hand + (22, -14)), 58 * 16, (132, 164, 218), -1, cv2.LINE_AA, 4)
    for i in range(3):
        cv2.line(picture, point(hand + (-24, i * 22 - 26)), point(hand + (30, i * 22 - 34)), (118, 148, 204), 17,
                 cv2.LINE_AA, 4)
    steam = np.zeros(picture.shape[:2], np.float32)
    for i in range(14):
        life = (t * 0.42 + i / 14) % 1
        x = 590 + 38 * np.sin(i * 2.1 + life * 5)
        cv2.circle(steam, (int(x + i * 7), int(500 - 190 * life)), int(12 + 26 * life), float(0.4 * (1 - life)), -1)
    steam = cv2.GaussianBlur(steam, (0, 0), 9)[..., None]
    picture = picture * (1 - steam) + 245 * steam
    picture += rng.normal(0, 1.4, picture.shape[:2])[..., None]
    return np.clip(np.rint(picture), 0, 255).astype(np.uint8)


def sound(pop=False):
    rng = np.random.default_rng(3)
    length = int(FRAMES / FPS * RATE)
    air = np.convolve(rng.normal(0, 1, length + 63), np.ones(64) / 64, "valid") * 0.05
    for at in TAPS:
        n = np.arange(int(0.12 * RATE)) / RATE
        tap = 0.45 * np.exp(-n / 0.025) * (np.sin(2 * np.pi * 2100 * n) * 0.6 + rng.normal(0, 0.25, len(n)))
        tap *= np.minimum(1, n / 0.002)
        a = int(at * RATE)
        air[a:a + len(tap)] += tap[:length - a]
    if pop:
        a = int(POP_AT * RATE)
        air[a:a + 48] += 0.8
    return np.clip(np.stack([air, air], axis=1), -0.98, 0.98).astype(np.float32)


def write(path, frames, samples, folder):
    wav = Path(folder) / "sound.wav"
    soundfile.write(wav, samples, RATE)
    with Writer(path, WIDTH, HEIGHT, FPS, audio=wav, crf=14) as video:
        for picture in frames:
            video.write(picture)


def faulty(clean):
    frames = list(clean)
    frames[FROZEN] = frames[FROZEN - 1]
    move = np.float32([[1, 0, SHIFT_PX], [0, 1, 0]])
    frames[SHIFT_FROM:] = [cv2.warpAffine(f, move, (WIDTH, HEIGHT), borderMode=cv2.BORDER_REPLICATE)
                           for f in frames[SHIFT_FROM:]]
    del frames[DROPPED]
    return frames


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("out_dir", nargs="?", default="out/sample")
    out = Path(parser.parse_args().out_dir)
    out.mkdir(parents=True, exist_ok=True)
    still, rng = backdrop(), np.random.default_rng(11)
    clean = [frame(still, k, rng) for k in range(FRAMES)]
    with tempfile.TemporaryDirectory() as folder:
        write(out / "clean.mp4", clean, sound(), folder)
        write(out / "take.mp4", faulty(clean), sound(pop=True), folder)
    print(f"wrote {out}/clean.mp4 and {out}/take.mp4")


if __name__ == "__main__":
    cli.run(main)
