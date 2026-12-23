"""Reading and writing video and sound through OpenCV and ffmpeg."""
import shutil
import subprocess
from pathlib import Path

import cv2
import numpy as np

from cli import InputError

RATE = 48000  # sound is handled at this many samples a second


def need_ffmpeg():
    for tool in ("ffmpeg", "ffprobe"):
        if not shutil.which(tool):
            raise InputError(f"{tool} is not on PATH; install ffmpeg first")


def scale_of(frame):
    """The pixel thresholds are written for a picture 1280 on its long side."""
    return max(frame.shape[:2]) / 1280


def read_video(path, least=1):
    """(frames, frames per second)."""
    path = Path(path)
    if not path.is_file():
        raise InputError(f"video not found: {path}")
    video = cv2.VideoCapture(str(path))
    frames = []
    while True:
        ok, frame = video.read()
        if not ok:
            break
        frames.append(frame)
    if len(frames) < least:
        raise InputError(f"{path}: not a video, or shorter than {least} frames")
    return frames, video.get(cv2.CAP_PROP_FPS) or 24


def has_sound(path):
    out = subprocess.run(["ffprobe", "-v", "error", "-select_streams", "a", "-show_entries", "stream=index",
                          "-of", "csv=p=0", str(path)], capture_output=True, text=True)
    return bool(out.stdout.strip())


def read_sound(path, before=""):
    """Stereo float samples, or None when the file has no sound. before: ffmpeg audio filters."""
    need_ffmpeg()
    if not has_sound(path):
        return None
    filters = ["-af", before] if before else []
    done = subprocess.run(["ffmpeg", "-v", "error", "-i", str(path), "-vn", *filters,
                           "-ar", str(RATE), "-ac", "2", "-f", "f32le", "-"], capture_output=True)
    if done.returncode or not done.stdout:
        raise InputError(f"ffmpeg could not read the sound of {path}")
    return np.frombuffer(done.stdout, np.float32).reshape(-1, 2).copy()


def save_image(path, picture):
    try:
        written = cv2.imwrite(str(path), picture)
    except cv2.error:
        written = False
    if not written:
        raise InputError(f"could not write {path}: check the folder and use .png or .jpg")


class Writer:
    """Takes BGR frames and encodes H.264. Optionally muxes an audio file."""

    def __init__(self, path, width, height, fps, audio=None, crf=17):
        need_ffmpeg()
        cmd = ["ffmpeg", "-v", "error", "-y", "-f", "rawvideo", "-pix_fmt", "bgr24",
               "-s", f"{width}x{height}", "-r", str(fps), "-i", "-"]
        if audio:
            cmd += ["-i", str(audio), "-c:a", "aac", "-b:a", "192k"]
        cmd += ["-c:v", "libx264", "-preset", "veryfast", "-crf", str(crf), "-pix_fmt", "yuv420p",
                "-movflags", "+faststart", str(path)]
        self.process = subprocess.Popen(cmd, stdin=subprocess.PIPE)

    def write(self, frame):
        self.process.stdin.write(frame.tobytes())

    def close(self):
        self.process.stdin.close()
        if self.process.wait():
            raise InputError("ffmpeg could not write the video")

    def __enter__(self):
        return self

    def __exit__(self, *exc):
        self.close()
