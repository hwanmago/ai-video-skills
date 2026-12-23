"""Ball flight: gravity, drag, spin (Magnus) and a spinning bounce. Compiled with numba."""
import _path  # noqa: F401  (finds cli.py and video.py in ../scripts)
import numpy as np
from numba import njit

import sport

M, R, G = sport.BALL_MASS, sport.BALL_RADIUS, sport.GRAVITY
EY, MU, IK = sport.RESTITUTION, sport.FRICTION, sport.INERTIA_FACTOR
K = 0.5 * sport.AIR_DENSITY * np.pi * R * R / M
CD = sport.DRAG_COEFFICIENT


@njit(cache=True)
def acceleration(v, w, drag):
    """v velocity, w spin (rad/s), drag 1 for air and 0 for vacuum."""
    speed = np.sqrt((v * v).sum())
    a = -drag * K * CD * speed * v
    a[1] -= G
    spin = np.sqrt((w * w).sum())
    if drag > 0 and spin > 1 and speed > 0.1:
        m = np.cross(w, v)
        lift = K / (2 + speed / (R * spin)) * speed * speed
        a = a + lift * m / (np.sqrt((m * m).sum()) + 1e-9)
    return a


@njit(cache=True)
def fly(p, v, w, seconds, rate, drag):
    """Positions every 1/rate s from p, bouncing on the ground. Returns (positions, bounces[t,x,y,z])."""
    dt = 1 / rate
    n = int(round(seconds * rate))
    out = np.empty((n + 1, 3))
    out[0] = p
    bounces = np.empty((4, 4))
    count = 0
    for i in range(n):
        k1 = acceleration(v, w, drag)
        k2 = acceleration(v + 0.5 * dt * k1, w, drag)
        q = p + dt * (v + 0.5 * dt * k1)
        vq = v + dt * k2
        if q[1] < R and vq[1] < 0:
            a = (p[1] - R) / (p[1] - q[1])
            hit = p + (q - p) * a
            impact = v + (vq - v) * a
            if count < 4:
                bounces[count, 0] = (i + a) * dt
                bounces[count, 1:] = hit
            count += 1
            vy = -impact[1]
            slip = np.array([impact[0] + w[2] * R, 0.0, impact[2] - w[0] * R])
            s = np.sqrt((slip * slip).sum())
            j = min(MU * (1 + EY) * vy, s / (1 + 1 / IK))
            impulse = -slip / (s + 1e-9) * j
            v = np.array([impact[0] + impulse[0], EY * vy, impact[2] + impulse[2]])
            w = w + np.cross(np.array([0.0, -R, 0.0]), impulse) / (IK * R * R)
            p = hit + v * dt * (1 - a)
        else:
            p, v, w = q, vq, w * (1 - 0.05 * drag * dt)
        out[i + 1] = p
    return out, bounces[:min(count, 4)]


@njit(cache=True)
def air(p, v, w, seconds, rate, drag):
    """Flight with no ground. Returns (positions, final velocity)."""
    dt = 1 / rate
    n = int(round(seconds * rate))
    out = np.empty((n + 1, 3))
    out[0] = p
    for i in range(n):
        k1 = acceleration(v, w, drag)
        p = p + dt * (v + 0.5 * dt * k1)
        v = v + dt * acceleration(v + 0.5 * dt * k1, w, drag)
        out[i + 1] = p
    return out, v


def topspin(v, rate):
    axis = np.array([v[2], 0.0, -v[0]])
    return axis / np.linalg.norm(axis) * rate


def reach(a, z, seconds, spin, rate=1000):
    """Velocity that carries the ball from a to z in the given time without a bounce."""
    v = (z - a) / seconds + np.array([0.0, 0.5 * G * seconds, 0.0])
    for _ in range(14):
        path, end = air(a, v, topspin(v, spin), seconds, rate, 1.0)
        miss = z - path[-1]
        if np.abs(miss).max() < 2e-3:
            break
        v = v + miss / seconds
    return v, path, end


def shot(a, z, seconds, bounce_share=None, bounce_at=None):
    """Racket to racket: through the air, one bounce on the receiver's side, up to the racket.

    Tries bounce places, moments and spin rates and keeps the one a hard court would most
    likely give. The bounce is fitted (speed ratios kept in a plausible band), not solved
    from the impact. Returns None when nothing clears the net.

    bounce_at = (x, z) on the ground fixes where the ball lands instead of choosing it.
    """
    best = None
    sign = np.sign(z[2])
    depths = (5.5, 6.5, 7.5, 8.5, 9.5, 10.5) if bounce_at is None else (abs(bounce_at[1]),)
    for depth in depths:  # distance of the bounce from the net
        if bounce_at is None and depth > min(abs(z[2]) - 0.8, sport.BASELINE - 0.1):
            continue
        for share in np.arange(0.46, 0.93, 0.03):
            for spin in (60, 160, 260):
                t1 = round(seconds * share, 3)
                f = (depth - a[2] * sign) / ((z[2] - a[2]) * sign)
                x = a[0] + (z[0] - a[0]) * f if bounce_at is None else bounce_at[0]
                bounce = np.array([x, R, depth * sign])
                v, first, ve = reach(a, bounce, t1, spin)
                crossing = np.argmax(np.sign(first[:, 2]) != np.sign(a[2]))
                net = first[crossing, 1]
                if net < 1.02 or ve[1] > -1:
                    continue
                v2, second, _ = reach(bounce, z, round(seconds - t1, 3), spin * 0.6)
                if second[1:, 1].min() < R - 1e-3:
                    continue
                up = -v2[1] / ve[1]
                along = np.hypot(v2[0], v2[2]) / np.hypot(ve[0], ve[2])
                cost = ((max(0, 0.68 - up) + max(0, up - 0.86)) * 4
                        + (max(0, 0.6 - along) + max(0, along - 0.92)) * 4
                        + 0.35 * max(0, net - 1.9)
                        + 0.1 * max(0, 6.5 - depth)       # short balls only when nothing else fits
                        + (0 if bounce_share is None else 3 * abs(share - bounce_share)))
                if best is None or cost < best["cost"]:
                    best = {"cost": cost, "path": np.vstack([first, second[1:]]), "bounce": bounce,
                            "bounce_time": t1, "net": float(net), "speed": float(np.linalg.norm(v) * 3.6),
                            "up_ratio": float(up), "along_ratio": float(along)}
    return best
