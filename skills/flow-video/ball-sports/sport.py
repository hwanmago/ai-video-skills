"""Physical constants and court landmarks. Tennis only; add another sport here."""

# Tennis ball and court air (ITF ball, sea level).
BALL_MASS = 0.057          # kg
BALL_RADIUS = 0.0335       # m
AIR_DENSITY = 1.21         # kg/m^3
GRAVITY = 9.81             # m/s^2
DRAG_COEFFICIENT = 0.5     # felt ball, roughly constant at playing speeds
RESTITUTION = 0.76         # hard court, vertical speed kept at the bounce
FRICTION = 0.55            # hard court
INERTIA_FACTOR = 0.55      # I / (m r^2) for a hollow ball

# Court, metres. x right, y up, z towards the camera. Net at z = 0.
BASELINE = 11.885
SERVICE = 6.4
SINGLES = 4.115
DOUBLES = 5.485
NET_POST = 6.4
NET_POST_HEIGHT = 1.07
NET_CENTRE_HEIGHT = 0.914


def _landmarks():
    points = {}
    for end, z in (("near", 1), ("far", -1)):
        for side, x in (("left", -1), ("right", 1)):
            points[f"{end}_baseline_doubles_{side}"] = (x * DOUBLES, 0.0, z * BASELINE)
            points[f"{end}_baseline_singles_{side}"] = (x * SINGLES, 0.0, z * BASELINE)
            points[f"{end}_service_{side}"] = (x * SINGLES, 0.0, z * SERVICE)
        points[f"{end}_service_centre"] = (0.0, 0.0, z * SERVICE)
    for side, x in (("left", -1), ("right", 1)):
        points[f"net_ground_{side}"] = (x * NET_POST, 0.0, 0.0)
        points[f"net_top_{side}"] = (x * NET_POST, NET_POST_HEIGHT, 0.0)
    points["net_top_centre"] = (0.0, NET_CENTRE_HEIGHT, 0.0)
    return points


LANDMARKS = _landmarks()

LINES = [  # pairs of ground points (x, z), for drawing and checking a camera
    ((-DOUBLES, BASELINE), (-DOUBLES, -BASELINE)), ((DOUBLES, BASELINE), (DOUBLES, -BASELINE)),
    ((-SINGLES, BASELINE), (-SINGLES, -BASELINE)), ((SINGLES, BASELINE), (SINGLES, -BASELINE)),
    ((-DOUBLES, -BASELINE), (DOUBLES, -BASELINE)), ((-DOUBLES, BASELINE), (DOUBLES, BASELINE)),
    ((-SINGLES, SERVICE), (SINGLES, SERVICE)), ((-SINGLES, -SERVICE), (SINGLES, -SERVICE)),
    ((0, -SERVICE), (0, SERVICE)),
]
