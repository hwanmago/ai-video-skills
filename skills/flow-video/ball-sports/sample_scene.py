"""Drawing the synthetic court: a known camera, two stand-in figures and a deliberately wrong ball.

Everything here is invented. The point is a clip whose true camera, contacts and
ball positions are known, so the tools can be checked without any generated footage.
"""
import _path  # noqa: F401  (finds cli.py and video.py in ../scripts)
import cv2
import numpy as np

import sport
from camera import Camera

WIDTH, HEIGHT, FPS, FRAMES = 1280, 720, 24, 150
SS = 2  # drawn twice as large, then scaled down for smooth edges
TRUE_CAMERA = (1700.0, 3.4, 24.0, 0.17, 0.3, 0.012)  # focal, height, distance, tilt, offset, yaw
# (frame, side, racket head centre in the world)
CONTACTS = [(24, "near", (1.6, 1.1, 12.2)), (58, "far", (1.3, 1.2, -12.0)),
            (92, "near", (-1.4, 1.3, 12.1)), (126, "far", (-1.2, 1.1, -12.1))]
SERVE_FROM, EXIT_TO = (-1.8, 1.2, -12.2), (1.5, 1.0, 12.4)
DOUBLED = 5  # frames for which the wrong ball carries on through the racket

camera = Camera(TRUE_CAMERA, WIDTH, HEIGHT)


def px(points):
    return np.round(camera.project(points) * SS * 8).astype(np.int32)  # 3 bit sub-pixel


def poly(image, points, colour):
    cv2.fillConvexPoly(image, px(points), colour, cv2.LINE_AA, 3)


def limb(image, a, b, thickness, colour):
    scale = camera.params[0] * SS / camera.distance_to(a)
    p = px([a, b])
    cv2.line(image, p[0].tolist(), p[1].tolist(), colour, max(1, int(thickness * scale)), cv2.LINE_AA, 3)


def disc(image, centre, radius, colour):
    scale = camera.params[0] * SS / camera.distance_to(centre)
    cv2.circle(image, px([centre])[0].tolist(), int(radius * scale * 8), colour, -1, cv2.LINE_AA, 3)


def court():
    image = np.full((HEIGHT * SS, WIDTH * SS, 3), (44, 28, 18), np.uint8)
    for x in range(0, WIDTH * SS, 150):  # folds in the backdrop, so the camera check has texture
        cv2.line(image, (x, 0), (x + 40, 200 * SS), (58, 40, 28), 14, cv2.LINE_AA)
    poly(image, [(-10, 0, -17), (10, 0, -17), (10, 0, 17), (-10, 0, 17)], (112, 74, 16))
    d, b = sport.DOUBLES, sport.BASELINE
    poly(image, [(-d, 0, -b), (d, 0, -b), (d, 0, b), (-d, 0, b)], (130, 78, 40))
    for (ax, az), (bx, bz) in sport.LINES:
        w = 0.05 if abs(az) < b - 0.1 or az != bz else 0.1
        if az == bz:
            poly(image, [(ax, 0, az - w / 2), (bx, 0, bz - w / 2), (bx, 0, bz + w / 2), (ax, 0, az + w / 2)],
                 (235, 235, 232))
        else:
            poly(image, [(ax - w / 2, 0, az), (bx - w / 2, 0, bz), (bx + w / 2, 0, bz), (ax + w / 2, 0, az)],
                 (235, 235, 232))
    grain = np.random.default_rng(3).normal(0, 4, (HEIGHT * SS // 4, WIDTH * SS // 4, 1))
    grain = cv2.resize(grain.astype(np.float32), (WIDTH * SS, HEIGHT * SS))[..., None]
    return np.clip(image + grain, 0, 255).astype(np.uint8)


def tape_height(x):
    return sport.NET_CENTRE_HEIGHT + (sport.NET_POST_HEIGHT - sport.NET_CENTRE_HEIGHT) * (x / sport.NET_POST) ** 2


def net(image):
    mesh = image.copy()
    for x in np.arange(-sport.NET_POST, sport.NET_POST + 0.01, 0.2):
        limb(mesh, (x, 0.03, 0), (x, tape_height(x), 0), 0.008, (20, 20, 20))
    for y in np.arange(0.1, 0.9, 0.1):
        limb(mesh, (-sport.NET_POST, y, 0), (sport.NET_POST, y, 0), 0.008, (20, 20, 20))
    cv2.addWeighted(mesh, 0.55, image, 0.45, 0, image)
    xs = np.linspace(-sport.NET_POST, sport.NET_POST, 41)
    cv2.polylines(image, [px([(x, tape_height(x), 0) for x in xs])], False, (240, 240, 238), 4 * SS, cv2.LINE_AA, 3)
    limb(image, (0, 0, 0), (0, sport.NET_CENTRE_HEIGHT, 0), 0.05, (240, 240, 238))
    for x in (-sport.NET_POST, sport.NET_POST):
        limb(image, (x, 0, 0), (x, sport.NET_POST_HEIGHT + 0.05, 0), 0.09, (200, 205, 205))


def ease(keys, frame):
    """Smooth interpolation through (frame, value) keys."""
    frames = [k for k, _ in keys]
    i = int(np.clip(np.searchsorted(frames, frame, side="right") - 1, 0, len(keys) - 2))
    (a, va), (b, vb) = keys[i], keys[i + 1]
    t = float(np.clip((frame - a) / (b - a), 0, 1))
    t = 0.5 * t + 0.5 * t * t * (3 - 2 * t)
    return np.asarray(va, float) * (1 - t) + np.asarray(vb, float) * t


def player_keys(side):
    """Where the player stands (x, z) and where the racket head is, relative to the body."""
    sign, hand = (1, 1) if side == "near" else (-1, -1)
    ready = (0.45 * hand, 1.05, -0.45 * sign)
    home = 12.7 * sign
    stand, racket = [], [(0, ready)]
    own = [(f, np.array(p)) for f, s, p in CONTACTS if s == side]
    other = [f for f, s, _ in CONTACTS if s != side]
    for f, point in own:
        spot = (point[0] - 0.9 * hand, point[2] + 0.6 * sign)
        stand += [(f - 5, spot), (f + 5, spot)]
        swing = point - (spot[0], 0, spot[1])
        racket += [(f - 20, ready), (f - 8, (1.1 * hand, 1.5, 0.55 * sign)), (f, swing),
                   (f + 8, (-0.6 * hand, 1.75, -0.15 * sign)), (f + 20, ready)]
    for f in other:
        if all(abs(f - g) > 12 for g, _ in own):
            stand.append((f, (-1.6 * hand if f < 100 else 1.4 * hand, home)))
    start = (-1.5 * hand, home)
    stand = [(0, start)] + sorted(stand) + [(FRAMES + 20, (0.3, home))]
    racket = sorted({f: v for f, v in racket}.items()) + [(FRAMES + 20, ready)]
    return stand, racket


def player(image, side, frame, keys):
    stand, racket = keys
    sign, hand = (1, 1) if side == "near" else (-1, -1)
    x, z = ease(stand, frame)
    previous = ease(stand, frame - 1)
    run = min(1.0, float(np.hypot(x - previous[0], z - previous[1])) * 12)
    step = np.sin(frame * 0.7) * 0.22 * run
    base = np.array([x, 0.0, z])
    at = lambda dx, y, dz=0.0: base + (dx, y, dz)
    shirt, shorts = ((74, 38, 22), (222, 222, 216)) if side == "near" else ((232, 232, 228), (200, 200, 205))
    skin, shoe = (118, 152, 200), (238, 238, 240)
    for leg, swing in ((-1, step), (1, -step)):
        hip, knee = at(leg * 0.14, 0.92), at(leg * 0.23 + swing * 0.5, 0.5 + max(swing, 0) * 0.3)
        ankle = at(leg * 0.25 + swing, 0.09 + max(swing, 0) * 0.4)
        limb(image, hip, knee, 0.17, skin)
        limb(image, hip, (hip + knee) / 2, 0.2, shorts)
        limb(image, knee, ankle, 0.12, skin)
        limb(image, ankle, ankle + (leg * 0.1, -0.03, 0), 0.13, shoe)
    limb(image, at(-0.15, 0.93), at(0.15, 0.93), 0.22, shorts)
    limb(image, at(0, 1.0), at(0, 1.4), 0.4, shirt)
    limb(image, at(-0.22, 1.43), at(0.22, 1.43), 0.17, shirt)
    head = base + ease(racket, frame)
    for s, target in ((hand, head), (-hand, at(-hand * 0.55, 1.0, -0.2 * sign))):
        shoulder = at(s * 0.26, 1.43)
        reach = target - shoulder
        grip = shoulder + reach / np.linalg.norm(reach) * min(0.6, np.linalg.norm(reach) - 0.3 if s == hand else 0.55)
        elbow = (shoulder + grip) / 2 + (s * 0.08, -0.12, 0)
        limb(image, shoulder, elbow, 0.11, skin)
        limb(image, shoulder, (shoulder + elbow) / 2, 0.14, shirt)
        limb(image, elbow, grip, 0.09, skin)
        if s == hand:
            neck = head + (grip - head) / np.linalg.norm(grip - head) * 0.17
            limb(image, grip, neck, 0.045, (30, 30, 30))
            centre = px([head])[0]
            scale = camera.params[0] * SS / camera.distance_to(head)
            axes = (int(0.13 * scale * 8), int(0.17 * scale * 8))
            for k in range(-2, 3):
                limb(image, head + (k * 0.04, -0.14, 0), head + (k * 0.04, 0.14, 0), 0.006, (215, 215, 215))
                limb(image, head + (-0.11, k * 0.05, 0), head + (0.11, k * 0.05, 0), 0.006, (215, 215, 215))
            cv2.ellipse(image, centre.tolist(), axes, 0, 0, 360, (40, 40, 210), max(2, int(0.028 * scale)),
                        cv2.LINE_AA, 3)
    disc(image, at(0, 1.66), 0.13, skin)
    disc(image, at(0, 1.73, 0.03 * sign), 0.12, (30, 34, 48))


def wrong_balls(frame):
    """The kind of ball a video model draws: straight, never bouncing, carrying on through rackets."""
    points = [(-10, SERVE_FROM)] + [(f, p) for f, _, p in CONTACTS] + [(FRAMES + 8, EXIT_TO)]
    balls = []
    for i, ((a, pa), (b, pb)) in enumerate(zip(points, points[1:])):
        pa, pb = np.array(pa, float), np.array(pb, float)
        last = i == len(points) - 2
        carry = 0 if last else DOUBLED
        if a <= frame < b + carry:
            balls.append(pa + (pb - pa) * (frame - a) / (b - a))
    return balls


class Scene:
    def __init__(self):
        self.background = court()
        self.keys = {side: player_keys(side) for side in ("near", "far")}

    def frame(self, k):
        image = self.background.copy()
        player(image, "far", k, self.keys["far"])
        net(image)
        player(image, "near", k, self.keys["near"])
        for point in wrong_balls(k):
            disc(image, point, sport.BALL_RADIUS * 1.6, (60, 235, 215))
        small = cv2.resize(image, (WIDTH, HEIGHT), interpolation=cv2.INTER_AREA)
        noise = np.random.default_rng(1000 + k).normal(0, 1.2, small.shape)
        return np.clip(np.rint(small + noise), 0, 255).astype(np.uint8)
