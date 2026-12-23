#!/usr/bin/env python3
"""Simulate the ball between the contacts marked in clip.json.

  flight.py clip.json [--json legs.json]

Prints each leg: speed off the racket, height over the net, where it bounces and
the speed kept at the bounce. Exit 2 when no believable flight exists for a leg.
"""
import _path  # noqa: F401  (finds cli.py and video.py in ../scripts)
import argparse
import json

import numpy as np
from scipy.optimize import least_squares

import camera as camera_mod
import cli
import clipfile
import physics
import players
import sport

LEAD_IN, LEAD_OUT = 1.25, 1.3  # s of flight before the first and after the last contact


def ground_point(spot, camera, sign):
    """Where on the court (x, z) a marked bounce is."""
    return least_squares(lambda p: camera.project([p[0], sport.BALL_RADIUS, p[1]])[0] - spot,
                         [0, 6.0 * sign]).x


def contact_point(contact, frame, plate, camera):
    """World position of the racket face: depth from the player's feet, the rest from the picture."""
    sign = contact["sign"]
    s = clipfile.scale_of(frame)
    feet = contact.get("feet")
    if feet is None:
        near, far = players.people(frame, plate, camera)
        box = near if sign > 0 else far
        if box is not None:
            feet = [box[0] + box[2] / 2, box[1] + box[3] - (6 if sign > 0 else 1) * s]
    if feet is None:
        z = 12.4 * sign
        print(f"warning: no {contact['side']} player found at frame {contact['frame']}; "
              'assuming the baseline (add "feet" to the contact)')
    else:
        z = least_squares(lambda p: camera.project([p[0], 0, p[1]])[0] - feet, [0, 12.0 * sign]).x[1]
    z -= 0.6 * sign  # contact is in front of the body, towards the net
    x, y = least_squares(lambda p: camera.project([p[0], p[1], z])[0] - contact["racket"], [0, 1.0]).x
    if y < 0.05 or y > 3.5:
        raise cli.InputError(f"contact at frame {contact['frame']} works out {y:.2f} m above the ground; "
                             'check its "racket" position, or add "feet"')
    return np.array([x, y, z])


class Flight:
    """The ball's position at any time of the output, and the legs it is made of."""

    def __init__(self, clip, frames, plate, camera):
        self.points = [contact_point(c, frames[c["frame"] - clip.first], plate, camera) for c in clip.contacts]
        self.times = [clip.time_of(c["frame"]) for c in clip.contacts]
        first, last = clip.contacts[0]["sign"], clip.contacts[-1]["sign"]
        self.legs = []
        serve = np.array([1.6, 1.1, -12.4 * first])
        self._add(self.times[0] - LEAD_IN, serve, self.points[0], LEAD_IN, clip.contacts[0],
                  "before the first contact", camera)
        for i in range(len(self.points) - 1):
            seconds = round(self.times[i + 1] - self.times[i], 3)
            self._add(self.times[i], self.points[i], self.points[i + 1], seconds, clip.contacts[i + 1],
                      f"frames {clip.contacts[i]['frame']} to {clip.contacts[i + 1]['frame']}", camera)
        away = np.array([1.2, 1.0, -12.6 * last])
        self._add(self.times[-1], self.points[-1], away, LEAD_OUT, {"bounce_share": 0.6},
                  "after the last contact", camera)

    def _add(self, start, a, z, seconds, arriving, label, camera):
        """arriving: the contact this leg ends at, which may say how or where it bounces."""
        at = None
        if "bounce" in arriving:
            sign = 1 if z[2] > 0 else -1
            at = ground_point(arriving["bounce"], camera, sign)
            if at[1] * sign <= 0.5 or (z[2] - at[1]) * sign < 0.5:
                raise cli.InputError(f"{label}: the marked bounce must be between the net and the racket")
        leg = physics.shot(a, z, seconds, arriving.get("bounce_share"), at)
        if leg is None:
            raise cli.InputError(f"no believable flight {label} ({seconds:.2f} s): the ball cannot clear "
                                 "the net and bounce in time; check the contact frames, rackets and output_fps")
        leg.update(start=start, seconds=seconds, label=label)
        self.legs.append(leg)

    def at(self, t):
        for leg in reversed(self.legs):
            if t >= leg["start"]:
                index = int(round((t - leg["start"]) * 1000))
                return leg["path"][min(index, len(leg["path"]) - 1)]
        return self.legs[0]["path"][0]


def build(clip, frames):
    camera = camera_mod.solve(clip.court, frames[0].shape[1], frames[0].shape[0])
    plate = players.plate_of(frames, clip)
    return camera, plate, Flight(clip, frames, plate, camera)


def report(flight):
    for leg in flight.legs:
        x, _, z = leg["bounce"]
        print(f"{leg['label']:28} {leg['speed']:4.0f} km/h  net {leg['net']:.2f} m  "
              f"bounce x {x:+.1f} z {z:+.1f}  kept {leg['up_ratio']:.2f} up {leg['along_ratio']:.2f} along")
        if leg["up_ratio"] > 0.95:
            print("  warning: this bounce keeps more speed than a court gives; check the two contacts")
        if abs(x) > sport.SINGLES:
            print("  warning: this bounce is outside the singles court")


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("clip")
    parser.add_argument("--json", help="write contacts and legs as JSON")
    args = parser.parse_args()
    clip = clipfile.Clip(args.clip)
    _, _, flight = build(clip, clip.read_frames())
    report(flight)
    if args.json:
        keys = ("start", "seconds", "speed", "net", "up_ratio", "along_ratio")
        data = {"contacts": [p.round(3).tolist() for p in flight.points],
                "legs": [{**{k: round(leg[k], 3) for k in keys}, "bounce": leg["bounce"].round(3).tolist()}
                         for leg in flight.legs]}
        with open(args.json, "w") as out:
            json.dump(data, out, indent=1)


if __name__ == "__main__":
    cli.run(main)
