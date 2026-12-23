"""clip.json: the one file that describes a clip. Loading, checking and reading frames.

{
  "video": "take.mp4",                 path, relative to clip.json
  "output_fps": 30,                    every source frame is shown once at this rate
  "frames": [0, 149],                  first and last source frame used
  "crop": null,                        or [x, y, width, height] of the source, 16:9
  "court": [{"point": "near_baseline_singles_left", "image": [u, v]}, ...],
  "contacts": [{"frame": 24, "side": "near", "racket": [u, v]}, ...],
  "clean_plate": null                  optional {"image": "plate.png", "box": [x, y, w, h]}
}

"point" is a name from sport.LANDMARKS or a world position [x, y, z] in metres.
Image positions are pixels of the cropped picture. "racket" is the centre of the
racket face at contact. A contact may also give "feet" [u, v] (where that player
stands) "bounce_share" (0..1, how far through the incoming flight the ball bounces) and
"bounce" [u, v] (the spot on the court, for example a line, where it lands on the way).
"""
import _path  # noqa: F401  (finds cli.py and video.py in ../scripts)
import json
import re
from pathlib import Path

import cv2
import numpy as np

import sport
from cli import InputError


def _line_of(text, key, index):
    found = [m.start() for m in re.finditer(rf'"{key}"\s*:', text)]
    return text.count("\n", 0, found[index]) + 1 if index < len(found) else 1


def _pair(value, what):
    if (not isinstance(value, list) or len(value) != 2
            or not all(isinstance(v, (int, float)) for v in value)):
        raise InputError(f"{what} must be [x, y] in pixels")
    return [float(v) for v in value]


class Clip:
    def __init__(self, path):
        self.path = Path(path)
        if not self.path.is_file():
            raise InputError(f"clip file not found: {self.path}")
        text = self.path.read_text()
        try:
            data = json.loads(text)
        except json.JSONDecodeError as e:
            raise InputError(f"{self.path} line {e.lineno}: not valid JSON ({e.msg})")
        for key in ("video", "output_fps", "frames", "court", "contacts"):
            if key not in data:
                raise InputError(f'{self.path}: "{key}" is missing')
        self.video = (self.path.parent / data["video"]).resolve()
        if not self.video.is_file():
            raise InputError(f"video not found: {self.video}")
        self.fps = float(data["output_fps"])
        if self.fps <= 0:
            raise InputError(f"{self.path}: output_fps must be above 0")
        frames = data["frames"]
        if len(frames) != 2 or not 0 <= frames[0] < frames[1]:
            raise InputError(f"{self.path}: frames must be [first, last] with first < last")
        self.first, self.last = int(frames[0]), int(frames[1])
        self.crop = data.get("crop")
        self.court = self._court(data["court"])
        self.contacts = self._contacts(data["contacts"], text)
        self.clean_plate = data.get("clean_plate")

    def _court(self, rows):
        out = []
        for i, row in enumerate(rows):
            point = row.get("point")
            if isinstance(point, str):
                if point not in sport.LANDMARKS:
                    raise InputError(f'{self.path}: court point {i + 1}: unknown name "{point}". '
                                     f'Known: {", ".join(sorted(sport.LANDMARKS))}')
                world = sport.LANDMARKS[point]
            elif isinstance(point, list) and len(point) == 3:
                world = tuple(float(v) for v in point)
            else:
                raise InputError(f'{self.path}: court point {i + 1}: "point" must be a name or [x, y, z]')
            out.append((world, _pair(row.get("image"), f"court point {i + 1} image")))
        if len(out) < 6:
            raise InputError(f"{self.path}: give at least 6 court points (got {len(out)})")
        return out

    def _contacts(self, rows, text):
        if len(rows) < 2:
            raise InputError(f"{self.path}: give at least 2 contacts")
        out = []
        for i, row in enumerate(rows):
            where = f"{self.path} line {_line_of(text, 'frame', i)}: contact {i + 1}"
            frame, side = row.get("frame"), row.get("side")
            if not isinstance(frame, int):
                raise InputError(f'{where}: "frame" must be a whole number')
            if side not in ("near", "far"):
                raise InputError(f'{where}: "side" must be "near" or "far"')
            if out and frame <= out[-1]["frame"]:
                raise InputError(f"{where}: frame {frame} is not after frame {out[-1]['frame']}")
            if out and side == out[-1]["side"]:
                raise InputError(f'{where}: two "{side}" contacts in a row; contacts must alternate')
            if not self.first <= frame <= self.last:
                raise InputError(f"{where}: frame {frame} is outside frames [{self.first}, {self.last}]")
            contact = {"frame": frame, "side": side, "sign": 1 if side == "near" else -1,
                       "racket": _pair(row.get("racket"), f"{where}: racket"),
                       "bounce_share": row.get("bounce_share")}
            for key in ("feet", "bounce"):
                if key in row:
                    contact[key] = _pair(row[key], f"{where}: {key}")
            out.append(contact)
        return out

    @property
    def count(self):
        return self.last - self.first + 1

    def time_of(self, source_frame):
        return (source_frame - self.first) / self.fps

    def read_frames(self):
        """The frames of the range, cropped, as BGR arrays."""
        video = cv2.VideoCapture(str(self.video))
        frames = []
        for index in range(self.last + 1):
            if not video.grab():
                raise InputError(f"{self.video} has only {index} frames, clip.json asks for {self.last + 1}")
            if index >= self.first:
                frame = video.retrieve()[1]
                if self.crop:
                    x, y, w, h = self.crop
                    frame = frame[y:y + h, x:x + w].copy()
                frames.append(frame)
        height, width = frames[0].shape[:2]
        if abs(width / height - 16 / 9) > 0.01:
            raise InputError(f"the picture is {width}x{height}; only 16:9 is supported (set crop)")
        return frames

    def source_fps(self):
        return cv2.VideoCapture(str(self.video)).get(cv2.CAP_PROP_FPS)


def scale_of(frame):
    """Pixel thresholds in the code are written for a 1280 wide picture."""
    return frame.shape[1] / 1280
