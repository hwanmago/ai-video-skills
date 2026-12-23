#!/usr/bin/env python3
"""Join shots into one film with straight cuts.

  join.py wide.mp4 hands.mp4@1.0-3.5 end.mp4@0-2 --out film.mp4

path@from-to uses that part, in seconds. Every shot is fitted to the size and
frame rate of the first one (bars are added rather than cropping); a shot without
sound gets silence.
"""
import argparse
import json
import re
import subprocess
from pathlib import Path

import cli
from video import RATE, need_ffmpeg


def probe(path):
    done = subprocess.run(["ffprobe", "-v", "error", "-show_entries",
                           "stream=codec_type,width,height,avg_frame_rate:format=duration",
                           "-of", "json", path], capture_output=True, text=True)
    if done.returncode:
        raise cli.InputError(f"cannot read {path}")
    info = json.loads(done.stdout)
    video = [s for s in info["streams"] if s["codec_type"] == "video"]
    if not video:
        raise cli.InputError(f"{path} has no picture")
    return video[0], any(s["codec_type"] == "audio" for s in info["streams"]), float(info["format"]["duration"])


def part(text):
    """(path, from, to)"""
    match = re.fullmatch(r"(.+)@(\d+(?:\.\d+)?)-(\d+(?:\.\d+)?)", text)
    path = match.group(1) if match else text
    if not match and "@" in text and not Path(text).is_file():
        raise cli.InputError(f"{text}: write a part as path@from-to, for example shot.mp4@1.5-3")
    if not Path(path).is_file():
        raise cli.InputError(f"shot not found: {path}")
    video, sound, length = probe(path)
    start, end = (float(match.group(2)), float(match.group(3))) if match else (0.0, length)
    if not 0 <= start < end <= length + 0.05:
        raise cli.InputError(f"{text}: the part must lie inside the {length:.2f} s of the shot")
    return path, start, end, video, sound


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("shots", nargs="+")
    parser.add_argument("--out", required=True)
    args = parser.parse_args()
    need_ffmpeg()
    shots = [part(text) for text in args.shots]
    cli.new_file(args.out, *(shot[0] for shot in shots))
    width, height, rate = shots[0][3]["width"], shots[0][3]["height"], shots[0][3]["avg_frame_rate"]
    inputs, filters, labels = [], [], ""
    for i, (path, start, end, _, sound) in enumerate(shots):
        inputs += ["-i", path]
        filters.append(f"[{i}:v:0]trim={start}:{end},setpts=PTS-STARTPTS,fps={rate},"
                       f"scale={width}:{height}:force_original_aspect_ratio=decrease,"
                       f"pad={width}:{height}:(ow-iw)/2:(oh-ih)/2,setsar=1,format=yuv420p[v{i}]")
        if sound:
            filters.append(f"[{i}:a:0]atrim={start}:{end},asetpts=PTS-STARTPTS,aresample={RATE},"
                           f"aformat=channel_layouts=stereo,apad,atrim=0:{end - start}[a{i}]")
        else:
            filters.append(f"anullsrc=r={RATE}:cl=stereo,atrim=0:{end - start}[a{i}]")
        labels += f"[v{i}][a{i}]"
    filters.append(f"{labels}concat=n={len(shots)}:v=1:a=1[v][a]")
    done = subprocess.run(["ffmpeg", "-v", "error", "-y", *inputs, "-filter_complex", ";".join(filters),
                           "-map", "[v]", "-map", "[a]", "-c:v", "libx264", "-preset", "veryfast", "-crf", "17",
                           "-c:a", "aac", "-b:a", "192k", "-movflags", "+faststart", args.out])
    if done.returncode:
        raise cli.InputError("ffmpeg could not join the shots")
    print(f"wrote {args.out}: {len(shots)} shots, {sum(e - s for _, s, e, _, _ in shots):.2f} s")


if __name__ == "__main__":
    cli.run(main)
