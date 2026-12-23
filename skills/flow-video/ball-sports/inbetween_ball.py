#!/usr/bin/env python3
"""The in-between step for a composited clip: twice the frame rate, ball drawn from its path.

  inbetween_ball.py clip.json out_dir [--audio sound.wav]

Run composite.py first. Writes out_dir/smooth (2N-1 frames) and
out_dir/smooth.mp4. Bodies move by optical flow; the ball is drawn from its own
simulated path; where the two neighbours disagree (a racket at full speed)
nothing is invented and the earlier frame is kept.
"""
import _path  # noqa: F401  (finds cli.py and video.py in ../scripts)
import argparse
from pathlib import Path

import cv2
import numpy as np

import ball
import cli
import clipfile
import flight as flight_mod
from video import Writer, need_ffmpeg, scale_of

FAST = [cv2.IMWRITE_PNG_COMPRESSION, 1]


def half_way(a, b, still=None):
    """The picture between a and b. still: the empty scene, if you have it.

    Unlike the general inbetween.py, a racket too fast to follow is not mixed:
    the earlier frame is kept there.
    """
    s = scale_of(a)
    height, width = a.shape[:2]
    small = (int(width / s / 2), int(height / s / 2))
    ga, gb = [cv2.cvtColor(cv2.resize(x, small, interpolation=cv2.INTER_AREA), cv2.COLOR_BGR2GRAY) for x in (a, b)]
    estimator = cv2.DISOpticalFlow_create(cv2.DISOPTICAL_FLOW_PRESET_MEDIUM)
    estimator.setFinestScale(0)
    forward = cv2.resize(estimator.calc(ga, gb, None), (width, height)) * (width / small[0])
    yy, xx = np.mgrid[0:height, 0:width].astype(np.float32)
    mid = cv2.remap(forward, xx - forward[..., 0] / 2, yy - forward[..., 1] / 2, cv2.INTER_LINEAR)
    from_a = cv2.remap(a, xx - mid[..., 0] / 2, yy - mid[..., 1] / 2, cv2.INTER_LINEAR,
                       borderMode=cv2.BORDER_REPLICATE).astype(np.float32)
    from_b = cv2.remap(b, xx + mid[..., 0] / 2, yy + mid[..., 1] / 2, cv2.INTER_LINEAR,
                       borderMode=cv2.BORDER_REPLICATE).astype(np.float32)
    result = (from_a + from_b) / 2
    disagreement = cv2.GaussianBlur(np.abs(from_a - from_b).max(2), (0, 0), 3 * s)
    keep = np.clip((disagreement - 18) / 12, 0, 1)
    keep = np.maximum(keep, cv2.dilate(keep, np.ones((int(5 * s) | 1,) * 2, np.uint8)))[..., None]
    result = result * (1 - keep) + a * keep
    moving = cv2.absdiff(a, b).max(2) if still is None else np.maximum(cv2.absdiff(a, still).max(2),
                                                                    cv2.absdiff(b, still).max(2))
    moving = cv2.dilate((moving > 18).astype(np.uint8), np.ones((int(15 * s) | 1,) * 2, np.uint8))
    moving = cv2.GaussianBlur(moving.astype(np.float32), (0, 0), 3 * s)[..., None]
    return np.clip(np.rint(result * moving + a * (1 - moving)), 0, 255).astype(np.uint8)


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("clip")
    parser.add_argument("out_dir")
    parser.add_argument("--audio", help="sound track to put under the smooth video")
    args = parser.parse_args()
    need_ffmpeg()
    clip = clipfile.Clip(args.clip)
    out = Path(args.out_dir)
    whole = sorted((out / "frames").glob("*.png"))
    if len(whole) != clip.count:
        raise cli.InputError(f"expected {clip.count} composited frames in {out}/frames, found {len(whole)}; "
                             "run composite.py first")
    if args.audio and not Path(args.audio).is_file():
        raise cli.InputError(f"audio file not found: {args.audio}")
    frames = clip.read_frames()
    camera, plate, flight = flight_mod.build(clip, frames)
    (out / "smooth").mkdir(exist_ok=True)
    for old in (out / "smooth").glob("*.png"):
        old.unlink()
    height, width = frames[0].shape[:2]
    index = 0

    def read(folder, k, flags=cv2.IMREAD_COLOR):
        return cv2.imread(str(out / folder / f"{k:04d}.png"), flags)

    with Writer(out / "smooth.mp4", width, height, clip.fps * 2, audio=args.audio) as video:
        def emit(picture):
            nonlocal index
            cv2.imwrite(str(out / "smooth" / f"{index:04d}.png"), picture, FAST)
            video.write(picture)
            index += 1

        for k in range(clip.count):
            emit(read("frames", k))
            if k == clip.count - 1:
                break
            between = half_way(read("clean", k), read("clean", k + 1), plate)
            front = (read("front", k, cv2.IMREAD_GRAYSCALE) > 127).astype(np.uint8)
            path = ball.exposure(flight, (k + 0.5) / clip.fps, clip.fps * 2)
            emit(ball.draw(between, camera, path, front)[0])
    print(f"wrote {index} frames at {clip.fps * 2:g} fps to {out}/smooth.mp4")


if __name__ == "__main__":
    cli.run(main)
