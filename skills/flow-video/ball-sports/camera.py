#!/usr/bin/env python3
"""Recover the locked camera from court points marked in clip.json.

  camera.py clip.json [--overlay overlay.png]

Prints focal length, height, distance, tilt and the reprojection error. With
--overlay it draws the court lines on the first frame so you can see the fit.
The optical centre is taken to be the middle of the picture.
"""
import _path  # noqa: F401  (finds cli.py and video.py in ../scripts)
import argparse

import cv2
import numpy as np
from scipy.optimize import least_squares

import cli
from video import save_image
import clipfile
import sport

NAMES = ("focal_px", "height_m", "distance_m", "tilt_rad", "offset_x_m", "yaw_rad")


class Camera:
    def __init__(self, params, width, height):
        self.params = np.asarray(params, float)
        self.width, self.height = width, height

    def project(self, points):
        f, h, d, pitch, x0, yaw = self.params
        q = np.atleast_2d(points) - np.array([x0, h, d])
        x = q[:, 0] * np.cos(yaw) + q[:, 2] * np.sin(yaw)
        z = -(-q[:, 0] * np.sin(yaw) + q[:, 2] * np.cos(yaw))
        y = q[:, 1]
        y2 = y * np.cos(pitch) + z * np.sin(pitch)
        z2 = z * np.cos(pitch) - y * np.sin(pitch)
        return np.c_[self.width / 2 + f * x / z2, self.height / 2 - f * y2 / z2]

    def distance_to(self, point):
        _, h, d, _, x0, _ = self.params
        return float(np.linalg.norm(np.asarray(point, float) - [x0, h, d]))

    def error(self, court):
        world = np.array([w for w, _ in court])
        image = np.array([i for _, i in court])
        return np.linalg.norm(self.project(world) - image, axis=1)


def solve(court, width, height):
    """Fit the camera to (world, image) pairs. Several starting guesses, best kept."""
    world = np.array([w for w, _ in court], float)
    image = np.array([i for _, i in court], float)
    scale = width / 1280

    def residual(p):
        return (Camera(p, width, height).project(world) - image).ravel() / scale

    best = None
    for f in (1000, 1800, 2600):
        for h in (1.8, 3.0, 5.0):
            for d in (16, 22, 30):
                fit = least_squares(residual, [f * scale, h, d, 0.15, 0, 0], loss="soft_l1", f_scale=3,
                                    x_scale=[500 * scale, 1, 3, 0.1, 1, 0.05], max_nfev=200)
                if best is None or fit.cost < best.cost:
                    best = fit
    camera = Camera(best.x, width, height)
    worst = camera.error(court).max()
    if not np.isfinite(worst) or best.x[1] <= 0 or worst > 25 * scale:
        raise cli.InputError(f"no camera fits these court points (worst miss {worst:.0f} px); "
                             "check the point names and pixel positions")
    return camera


def draw_overlay(camera, frame):
    picture = frame.copy()
    for (ax, az), (bx, bz) in sport.LINES:
        t = np.linspace(0, 1, 40)[:, None]
        line = np.array([ax, 0, az]) + t * (np.array([bx, 0, bz]) - np.array([ax, 0, az]))
        cv2.polylines(picture, [camera.project(line).round().astype(int)], False, (0, 220, 255), 1, cv2.LINE_AA)
    return picture


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("clip")
    parser.add_argument("--overlay", help="write the fitted court lines over the first frame")
    args = parser.parse_args()
    clip = clipfile.Clip(args.clip)
    frame = clip.read_frames()[0]
    camera = solve(clip.court, frame.shape[1], frame.shape[0])
    for name, value in zip(NAMES, camera.params):
        print(f"{name:12} {value:.3f}")
    error = camera.error(clip.court)
    print(f"miss         mean {error.mean():.1f} px, worst {error.max():.1f} px")
    if args.overlay:
        save_image(args.overlay, draw_overlay(camera, frame))


if __name__ == "__main__":
    cli.run(main)
