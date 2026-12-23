#!/usr/bin/env python3
"""Add the frame half way between every two frames: twice the frame rate, or smooth slow motion.

  inbetween.py take.mp4 smooth.mp4

Things move along their optical flow. Where something is too fast to follow (a
hand or a racket at full swing) the earlier frame is kept there, and a faint
double can remain: look before you use it. N frames become 2N-1; the sound is
copied. Do not use it across a cut.
"""
import argparse
import functools

import cv2
import numpy as np

import cli
from video import Writer, read_video, scale_of


@functools.lru_cache(maxsize=1)
def flow_estimator():
    """One estimator for every pair: making one per frame is wasted work."""
    estimator = cv2.DISOpticalFlow_create(cv2.DISOPTICAL_FLOW_PRESET_MEDIUM)
    estimator.setFinestScale(0)
    estimator.setPatchSize(12)
    estimator.setPatchStride(3)
    estimator.setGradientDescentIterations(25)
    estimator.setVariationalRefinementIterations(5)
    return estimator


def half_way(a, b):
    """The picture between a and b.

    Flow is measured both ways; each pixel takes the direction whose two sides
    agree better, so a thin moving thing (a spoon handle, a cable) stays whole.
    Where neither direction agrees (a racket at full swing) nothing is invented
    and the earlier frame is kept.
    """
    s = scale_of(a)
    height, width = a.shape[:2]
    small = (int(width / s / 2), int(height / s / 2))
    ga, gb = [cv2.cvtColor(cv2.resize(x, small, interpolation=cv2.INTER_AREA), cv2.COLOR_BGR2GRAY) for x in (a, b)]
    estimator = flow_estimator()
    yy, xx = np.mgrid[0:height, 0:width].astype(np.float32)

    def pull(picture, flow, share):
        return cv2.remap(picture, xx + share * flow[..., 0], yy + share * flow[..., 1], cv2.INTER_LINEAR,
                         borderMode=cv2.BORDER_REPLICATE).astype(np.float32)

    sides, misses = [], []
    for first, second, gray_first, gray_second in ((a, b, ga, gb), (b, a, gb, ga)):
        flow = cv2.resize(estimator.calc(gray_first, gray_second, None), (width, height)) * (width / small[0])
        middle = cv2.remap(flow, xx - flow[..., 0] / 2, yy - flow[..., 1] / 2, cv2.INTER_LINEAR)
        from_first, from_second = pull(first, middle, -0.5), pull(second, middle, 0.5)
        sides.append((from_first + from_second) / 2)
        misses.append(cv2.GaussianBlur(np.abs(from_first - from_second).max(2), (0, 0), 5 * s))
    weight = (1 / (1 + np.exp(np.clip((misses[0] - misses[1]) / 2, -30, 30))))[..., None]
    result = sides[0] * weight + sides[1] * (1 - weight)
    neither = cv2.GaussianBlur(np.minimum(*misses), (0, 0), 3 * s)
    keep = np.clip((neither - 34) / 20, 0, 1)[..., None]
    return np.clip(np.rint(result * (1 - keep) + a * keep), 0, 255).astype(np.uint8)


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("take")
    parser.add_argument("out")
    args = parser.parse_args()
    cli.new_file(args.out, args.take)
    frames, fps = read_video(args.take, least=2)
    height, width = frames[0].shape[:2]
    from video import has_sound
    sound = args.take if has_sound(args.take) else None
    with Writer(args.out, width, height, fps * 2, audio=sound) as video:
        for i, (a, b) in enumerate(zip(frames, frames[1:]), 1):
            video.write(a)
            video.write(half_way(a, b))
            if i % 25 == 0:
                print(f"{i}/{len(frames) - 1} frames added", flush=True)
        video.write(frames[-1])
    print(f"wrote {args.out}: {2 * len(frames) - 1} frames at {fps * 2:g} fps")


if __name__ == "__main__":
    cli.run(main)
