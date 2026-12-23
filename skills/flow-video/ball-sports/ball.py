"""Taking the generated ball out of a frame and drawing the simulated one in.

The colour thresholds are for a yellow tennis ball; pixel sizes are for a 1280 wide
picture and are scaled. Every function returns a new picture; composite.py keeps
only the pixels inside the changed mask.
"""
import _path  # noqa: F401  (finds cli.py and video.py in ../scripts)
import cv2
import numpy as np

import sport
from clipfile import scale_of

BALL_BGR = (62, 232, 214)
SEAM_BGR = (225, 240, 238)
DRAW_RADIUS = 1.55   # drawn a little larger than life so it reads on a phone
SUBSTEPS = 14        # positions drawn per frame, which is the motion blur
SHUTTER = 0.5        # of the frame time


def _kernel(size):
    size = int(size) | 1
    return np.ones((size, size), np.uint8)


def erase(frame, plate, racket=None):
    """Remove the generated ball and its colour on the strings. racket = (u, v, radius) near a contact."""
    s = scale_of(frame)
    picture, base = frame.astype(np.float32), plate.astype(np.float32)
    hsv = cv2.cvtColor(frame, cv2.COLOR_BGR2HSV)
    hue, sat, val = hsv[..., 0], hsv[..., 1], hsv[..., 2]
    blur = cv2.GaussianBlur(picture, (0, 0), 1.3 * s) - cv2.GaussianBlur(base, (0, 0), 1.3 * s)
    difference = np.abs(blur).max(2)
    soft = cv2.GaussianBlur(picture, (0, 0), 1.1 * s)
    green = soft[..., 1] - 0.5 * (soft[..., 0] + soft[..., 2])
    plate_green = base[..., 1] - 0.5 * (base[..., 0] + base[..., 2])
    # A ball is only looked for where there is a solid core of ball colour; the loose tests
    # then take its blurred halo. Without the core, skin edges against a dark wall pass as
    # "yellow" and arms get smeared.
    core = (hue >= 24) & (hue <= 48) & (sat > 110) & (val > 120) & (difference > 30)
    loose = (hue > 25) & (hue < 80) & (sat > 70) & (val > 60) & (difference > 14)
    loose |= (green > plate_green + 16) & (hue > 23) & (hue < 100) & (difference > 10)
    near_core = cv2.dilate(core.astype(np.uint8), _kernel(13 * s)) > 0
    yellow = (loose & near_core).astype(np.uint8)
    yellow = cv2.dilate(yellow, cv2.getStructuringElement(2, (int(5 * s) | 1,) * 2))
    result = frame
    if yellow.any():
        solid = ((difference > (17 if racket else 45)).astype(np.uint8) & (1 - cv2.erode(yellow, _kernel(3))))
        solid = cv2.morphologyEx(solid, cv2.MORPH_OPEN, _kernel(5 * s))
        rim = cv2.dilate(solid, _kernel(5 * s))
        count, labels, stats, _ = cv2.connectedComponentsWithStats(yellow)
        on_body = np.zeros_like(yellow)
        for i in range(1, count):
            part = labels == i
            if stats[i][4] > (60 * s) ** 2:   # far larger than a ball: clothing, leave it
                yellow[part] = 0
            elif rim[part].mean() > 0.22:     # in front of a player or racket
                on_body[part] = 1
        off = (yellow > 0) & (on_body == 0)
        alpha = cv2.GaussianBlur(off.astype(np.float32), (0, 0), 1.2 * s)[..., None]
        alpha = np.maximum(alpha, off[..., None])
        result = np.rint(picture * (1 - alpha) + base * alpha).astype(np.uint8)
        if on_body.any():
            result = cv2.inpaint(result, on_body, 3 * s, cv2.INPAINT_TELEA)
    if racket:
        # what the generated ball left on the strings: give it the colour of the court behind
        u, v, radius = racket
        yy, xx = np.mgrid[0:frame.shape[0], 0:frame.shape[1]].astype(np.float32)
        zone = np.clip(1.5 - np.hypot(xx - u, yy - v) / (radius * s) * 1.5, 0, 1)
        zone *= cv2.dilate(core.astype(np.uint8), _kernel(17 * s))   # only beside a ball that was there
        q = cv2.cvtColor(result, cv2.COLOR_BGR2HSV)
        current = result.astype(np.float32)
        soft = cv2.GaussianBlur(current, (0, 0), 1.2 * s)
        green = soft[..., 1] - 0.5 * (soft[..., 0] + soft[..., 2])
        tint = (green > plate_green + 5) & (q[..., 0] > 23) & (q[..., 0] < 105) & (difference > 12)
        tint = cv2.dilate(tint.astype(np.uint8), _kernel(3 * s)).astype(np.float32)
        tint = (cv2.GaussianBlur(tint, (0, 0), 1.2 * s) * zone)[..., None]
        luma = np.array([0.114, 0.587, 0.299], np.float32)
        lift = np.maximum(current @ luma - base @ luma, 0)[..., None]
        result = np.clip(np.rint(current * (1 - tint) + tint * (base + lift)), 0, 255).astype(np.uint8)
    return result


def occluder(clean, plate, camera, racket=None):
    """Mask of the near player's body, which is always in front of the ball. Strings never hide it."""
    s = scale_of(clean)
    difference = cv2.absdiff(cv2.GaussianBlur(clean, (0, 0), 1.3 * s), cv2.GaussianBlur(plate, (0, 0), 1.3 * s))
    mask = (difference.max(2) > 40).astype(np.uint8)
    mask = cv2.morphologyEx(mask, cv2.MORPH_CLOSE, _kernel(7 * s))
    opened = cv2.morphologyEx(mask, cv2.MORPH_OPEN, cv2.getStructuringElement(2, (int(15 * s) | 1,) * 2))
    count, labels, stats, _ = cv2.connectedComponentsWithStats(opened)
    net = camera.project([0, 0, 0])[0][1]
    front = np.zeros_like(mask)
    for i in range(1, count):
        if stats[i][1] + stats[i][3] > net and stats[i][4] > 1500 * s * s:
            front |= cv2.dilate((labels == i).astype(np.uint8), _kernel(9 * s))
    front &= mask
    if racket:
        cv2.circle(front, (int(racket[0]), int(racket[1])), int(58 * s), 0, -1)
    return front


def draw(picture, camera, path, front):
    """Draw ball and shadow along path (world positions within one shutter). Returns (picture, changed mask)."""
    s = scale_of(picture)
    height, width = picture.shape[:2]
    image = picture.astype(np.float32)
    changed = np.zeros((height, width), bool)
    focal = camera.params[0]
    # shadow, from a low sun to the right
    ground = np.array([(p[0] - 1.3 * p[1], 0.0, p[2] + 0.1 * p[1]) for p in path])
    spots = camera.project(ground)
    x0, y0 = np.maximum((spots.min(0) - 30 * s).astype(int), 0)
    x1, y1 = np.minimum((spots.max(0) + 30 * s).astype(int), [width, height])
    if x1 > x0 + 4 and y1 > y0 + 4:
        yy, xx = np.mgrid[y0:y1, x0:x1]
        shade = np.zeros(yy.shape, np.float32)
        for point, spot in zip(path, spots):
            r = focal * 0.042 / camera.distance_to([point[0], 0, point[2]])
            spread = 1 + point[1] * 0.5
            shade += np.exp(-(((xx - spot[0]) / (r * 1.25 * spread)) ** 2
                              + ((yy - spot[1]) / (r * 0.6 * spread)) ** 2)) / spread / len(path)
        shade[shade < 0.03] = 0
        shade *= 1 - front[y0:y1, x0:x1]
        image[y0:y1, x0:x1] *= 1 - 0.5 * shade[..., None]
        changed[y0:y1, x0:x1] |= shade > 0
    # ball
    centres = camera.project(path)
    radii = np.array([focal * sport.BALL_RADIUS * DRAW_RADIUS / camera.distance_to(p) for p in path])
    reach = radii.max() + 3 * s
    x0, y0 = np.maximum((centres.min(0) - reach).astype(int), 0)
    x1, y1 = np.minimum((centres.max(0) + reach).astype(int) + 1, [width, height])
    if x1 <= x0 + 2 or y1 <= y0 + 2:
        return np.clip(np.rint(image), 0, 255).astype(np.uint8), changed
    yy, xx = np.mgrid[y0:y1, x0:x1].astype(np.float32)
    alpha = np.zeros(yy.shape, np.float32)
    colour = np.zeros(yy.shape + (3,), np.float32)
    for (u, v), r in zip(centres, radii):
        dx, dy = (xx - u) / r, (yy - v) / r
        rr = np.sqrt(dx * dx + dy * dy)
        a = np.clip((1 - rr) * r + 0.5, 0, 1)
        nz = np.sqrt(np.clip(1 - rr * rr, 0, 1))
        light = (0.62 + 0.2 * np.clip(-dy, 0, 1) + 0.78 * np.clip(0.72 * dx - 0.55 * dy + 0.42 * nz, 0, 1))[..., None]
        seam = np.exp(-((np.abs(dx * 0.8 + dy * 0.5) - 0.45 * np.sqrt(np.clip(1 - dy * dy, 0, 1))) / 0.12) ** 2)
        seam = seam[..., None] * 0.25
        tone = np.array(BALL_BGR, np.float32) * light * (1 - seam) + np.array(SEAM_BGR, np.float32) * light * seam
        alpha += a / len(path)
        colour += np.clip(tone, 0, 255) * a[..., None] / len(path)
    visible = np.ones_like(alpha)
    middle = path[len(path) // 2]
    if middle[2] < 0:   # beyond the net: seen through the mesh below the tape
        d = camera.params[2]
        tape = camera.project([middle[0] * d / (d - middle[2]), 0.95, 0.0])[0][1]
        visible *= np.where(yy > tape, 0.72, 1)
    visible *= 1 - cv2.GaussianBlur(front[y0:y1, x0:x1].astype(np.float32), (0, 0), 0.8 * s)
    alpha *= visible
    colour *= visible[..., None]
    image[y0:y1, x0:x1] = image[y0:y1, x0:x1] * (1 - alpha[..., None]) + colour
    changed[y0:y1, x0:x1] |= alpha > 0.002
    return np.clip(np.rint(image), 0, 255).astype(np.uint8), changed


def exposure(flight, t, fps):
    """World positions the ball passes through while the shutter is open around time t."""
    return np.array([flight.at(t + (i / (SUBSTEPS - 1) - 0.5) * SHUTTER / fps) for i in range(SUBSTEPS)])
