#!/usr/bin/env python3
"""Put each sound of a take (a hit, a tap, a step) on the moment you see it.

  align_sound.py take.mp4 --at 0.80 --at 1.93 --out sound.wav
  align_sound.py take.mp4 --at 0.80 --out fixed.mp4

--at is where a sound belongs, in seconds of the result. The loudest burst near
each one is found, the sound is cut between them and each piece is shifted onto
its moment. --speed plays the take faster or slower first (pitch kept); --start
and --seconds use part of it. An .mp4 result keeps the picture as it is, so it
needs --speed 1 and no --start.
"""
import argparse
import subprocess
import tempfile
from pathlib import Path

import numpy as np
import soundfile

import cli
from video import RATE, need_ffmpeg, read_sound, read_video

HOP = 96              # 2 ms
WINDOW = (0.2, 0.25)  # search this long before and after the expected moment, s


def envelope(samples):
    mono = np.abs(samples).max(1)
    usable = len(mono) // HOP * HOP
    return mono[:usable].reshape(-1, HOP).max(1)


def onset(env, t):
    """(start of the loudest burst near t, its level), or None."""
    low = max(0, int((t - WINDOW[0]) * RATE / HOP))
    high = min(len(env), int((t + WINDOW[1]) * RATE / HOP))
    if high <= low:
        return None
    peak = low + int(np.argmax(env[low:high]))
    start = peak
    while start > low and env[start - 1] > 0.3 * env[peak]:
        start -= 1
    return start * HOP / RATE, float(env[peak])


def align(sound, times, seconds):
    env = envelope(sound)
    hits = [onset(env, t) or (t, 0.0) for t in times]
    total = int(round(seconds * RATE))
    out = np.zeros((total, 2), np.float32)
    edges = [0.0] + [(a + b) / 2 for a, b in zip(times, times[1:])] + [seconds]
    fade = int(0.03 * RATE)
    loudest = max([level for _, level in hits] + [0.05])
    for i, (t, (found, level)) in enumerate(zip(times, hits)):
        shift = int(round((found - t) * RATE)) if level >= 0.05 else 0
        a = int(edges[i] * RATE) - fade
        z = int(edges[i + 1] * RATE) + fade
        index = np.arange(max(a, 0), min(z, total))
        source = index + shift
        ok = (source >= 0) & (source < len(sound))
        ramp_in = (index - a + 1) / (2 * fade) if i else 1
        ramp_out = (z - index) / (2 * fade) if i < len(times) - 1 else 1
        ramp = np.minimum(1, np.minimum(ramp_in, ramp_out)) * np.ones(len(index))
        out[index[ok]] += sound[source[ok]] * ramp[ok][:, None]
    out *= min(2.2, 0.72 / loudest)
    return np.clip(out, -0.97, 0.97), [(t, found, level) for t, (found, level) in zip(times, hits)]


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("take")
    parser.add_argument("--at", type=float, action="append", required=True)
    parser.add_argument("--out", required=True)
    parser.add_argument("--speed", type=float, default=1.0)
    parser.add_argument("--start", type=float, default=0.0)
    parser.add_argument("--seconds", type=float, help="length of the result")
    args = parser.parse_args()
    cli.new_file(args.out, args.take)
    if args.seconds is not None and args.seconds <= 0:
        raise cli.InputError("--seconds must be more than 0")
    if args.start < 0:
        raise cli.InputError("--start cannot be negative")
    need_ffmpeg()
    if not 0.5 <= args.speed <= 2.0:
        raise cli.InputError("--speed must be between 0.5 and 2")
    video_out = args.out.lower().endswith((".mp4", ".mov"))
    if video_out and (args.speed != 1 or args.start):
        raise cli.InputError("an .mp4 result keeps the picture: write a .wav when using --speed or --start")
    frames, fps = read_video(args.take)
    sound = read_sound(args.take, f"atrim=start={args.start},asetpts=PTS-STARTPTS,atempo={args.speed}")
    if sound is None:
        raise cli.InputError(f"{args.take} has no sound to align")
    seconds = args.seconds if args.seconds is not None else (len(frames) / fps - args.start) / args.speed
    times = sorted(args.at)
    if times[0] < 0 or times[-1] >= seconds:
        raise cli.InputError(f"every --at must lie inside the {seconds:.2f} s result")
    out, hits = align(sound, times, seconds)
    for t, found, level in hits:
        print(f"moment {t:6.3f} s  sound was at {found:6.3f} s ({found - t:+.3f})  level {level:.2f}")
        if level < 0.05:
            print("  warning: no clear sound near this moment, left as it was")
    if not video_out:
        soundfile.write(args.out, out, RATE)
    else:
        with tempfile.TemporaryDirectory() as folder:
            wav = Path(folder) / "sound.wav"
            soundfile.write(wav, out, RATE)
            done = subprocess.run(["ffmpeg", "-v", "error", "-y", "-i", args.take, "-i", str(wav), "-map", "0:v:0",
                                   "-map", "1:a:0", "-c:v", "copy", "-c:a", "aac", "-b:a", "192k", args.out])
            if done.returncode:
                raise cli.InputError("ffmpeg could not write the result")
    print(f"wrote {args.out}")


if __name__ == "__main__":
    cli.run(main)
