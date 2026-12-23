"""The empty court (plate) and where the two players are in a frame."""
import cv2
import numpy as np

from clipfile import scale_of

PLAYER_HEIGHT = 1.8  # m, only used to reject blobs that are too small to be a person


def smooth(image, s):
    return cv2.GaussianBlur(image, (0, 0), 1.3 * s).astype(np.int16)


def plate_of(frames, clip=None):
    """Median of frames spread over the take: what is left when everyone has moved."""
    picks = np.array(frames[::max(1, len(frames) // 33)])
    plate = np.empty_like(picks[0])
    for y in range(0, plate.shape[0], 120):
        plate[y:y + 120] = np.median(picks[:, y:y + 120], axis=0)
    if clip is not None and clip.clean_plate:
        # a player who stands still stays in the median: take that box from another picture
        other = cv2.imread(str(clip.path.parent / clip.clean_plate["image"]))
        if other is None:
            from cli import InputError
            raise InputError(f"clean_plate image not found: {clip.clean_plate['image']}")
        other = cv2.resize(other, plate.shape[1::-1], interpolation=cv2.INTER_AREA)
        x, y, w, h = clip.clean_plate["box"]
        mask = np.zeros(plate.shape[:2], np.float32)
        mask[y:y + h, x:x + w] = 1
        mask = cv2.GaussianBlur(mask, (0, 0), 7 * scale_of(plate))[..., None]
        plate = (plate * (1 - mask) + other * mask).astype(np.uint8)
    return plate


def people(frame, plate, camera):
    """Boxes (x, y, w, h, area) of the near and far player, or None."""
    s = scale_of(frame)
    difference = np.abs(smooth(frame, s) - smooth(plate, s)).max(2)
    mask = (difference > 34).astype(np.uint8)
    mask = cv2.morphologyEx(mask, cv2.MORPH_OPEN, np.ones((3, 3), np.uint8))
    size = int(13 * s) | 1
    mask = cv2.morphologyEx(mask, cv2.MORPH_CLOSE, np.ones((size, size), np.uint8))
    count, _, stats, _ = cv2.connectedComponentsWithStats(mask)
    net = camera.project([0, 0, 0])[0][1]
    focal = camera.params[0]
    tall = {side: focal * PLAYER_HEIGHT / camera.distance_to([0, 0, z])
            for side, z in (("near", 11.9), ("far", -11.9))}
    found = {"near": None, "far": None}
    for i in range(1, count):
        x, y, w, h, area = stats[i]
        side = "near" if y + h > net else "far"
        if h < 0.4 * tall[side] or h > 2.5 * tall[side]:
            continue
        if found[side] is None or area > found[side][4]:
            found[side] = (int(x), int(y), int(w), int(h), int(area))
    return found["near"], found["far"]
