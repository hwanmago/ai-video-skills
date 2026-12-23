#!/usr/bin/env python3
"""Fit the take's own sound to the output speed and put each hit on its contact frame.

  align_contacts.py clip.json out.wav
"""
import argparse

import _path  # noqa: F401  (finds cli.py and video.py in ../scripts)
import soundfile

import align_sound
import cli
import clipfile
from video import RATE, read_sound


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("clip")
    parser.add_argument("out_wav")
    args = parser.parse_args()
    cli.new_file(args.out_wav, args.clip)
    clip = clipfile.Clip(args.clip)
    source_fps = clip.source_fps()
    tempo = clip.fps / source_fps
    if not 0.5 <= tempo <= 2.0:
        raise cli.InputError(f"output_fps is {tempo:.2f} times the source rate; keep it between 0.5 and 2")
    sound = read_sound(clip.video, f"atrim=start={clip.first / source_fps},asetpts=PTS-STARTPTS,atempo={tempo}")
    if sound is None:
        raise cli.InputError(f"{clip.video} has no sound to align")
    out, hits = align_sound.align(sound, [clip.time_of(c["frame"]) for c in clip.contacts], clip.count / clip.fps)
    for t, found, level in hits:
        print(f"contact {t:6.3f} s  sound was at {found:6.3f} s ({found - t:+.3f})  level {level:.2f}")
        if level < 0.05:
            print("  warning: no clear hit near this contact, left as it was")
    soundfile.write(args.out_wav, out, RATE)
    print(f"wrote {args.out_wav}")


if __name__ == "__main__":
    cli.run(main)
