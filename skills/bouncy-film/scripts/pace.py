#!/usr/bin/env python3
"""Measure how much a film moves. It measures movement, not quality.

    python3 scripts/pace.py out/snooze.mp4

still   share of 60 fps frame steps in which under 0.3 % of the picture changes (keep under 2 %,
        not counting a planned pause)
area    median share of the picture that changes from one 60 fps frame to the next (7 % or more)
moving  share of frames (at 30 fps, 64x64 grey) that differ from the one before
big     big screen changes per second (a jump counted once)
stills  stretches over 0.35 s where nothing moves
"""
import subprocess
import sys

import numpy as np

if len(sys.argv) != 2:
    sys.exit(__doc__)
raw = subprocess.run(
    ["ffmpeg", "-v", "error", "-i", sys.argv[1], "-vf", "fps=30,scale=64:64,format=gray", "-f", "rawvideo", "-"],
    capture_output=True, check=True,
).stdout
frames = np.frombuffer(raw, np.uint8).reshape(-1, 64, 64).astype(float)
diff = np.abs(np.diff(frames, axis=0)).mean((1, 2))
seconds = len(frames) / 30

big = int(np.sum((diff > 12) & ~np.concatenate([[False], diff[:-1] > 12])))
stills, run = [], 0
for i, moving in enumerate(np.append(diff > 0.5, True)):
    if moving:
        if run > 10:
            stills.append((round((i - run) / 30, 2), round(run / 30, 2)))
        run = 0
    else:
        run += 1

fine = subprocess.run(
    ["ffmpeg", "-v", "error", "-i", sys.argv[1], "-vf", "fps=60,scale=270:480,format=gray", "-f", "rawvideo", "-"],
    capture_output=True, check=True,
).stdout
fine = np.frombuffer(fine, np.uint8).reshape(-1, 480, 270).astype(np.int16)
area = np.array([(np.abs(b - a) > 6).mean() for a, b in zip(fine, fine[1:])])

print(f"length {seconds:.2f} s")
print(f"still  {100 * (area < 0.003).mean():.1f} %")
print(f"area   {100 * np.median(area):.1f} %")
print(f"moving {100 * (diff > 0.5).mean():.0f} %")
print(f"big    {big / seconds:.2f} per second ({big})")
print(f"stills over 0.35 s (start, length): {stills}")
