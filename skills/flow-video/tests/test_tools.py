"""The general tools, against faults planted in a drawn scene.  python -m unittest discover -s tests"""
import shutil
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

import cv2
import numpy as np

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "scripts"))

import make_sample as scene  # noqa: E402
from inbetween import half_way  # noqa: E402
import take_check  # noqa: E402
import video  # noqa: E402


def run(name, *args):
    return subprocess.run([sys.executable, ROOT / "scripts" / name, *map(str, args)], capture_output=True, text=True)


class Tools(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.temp = Path(tempfile.mkdtemp())
        assert run("make_sample.py", cls.temp).returncode == 0
        cls.clean = video.read_video(cls.temp / "clean.mp4")[0]

    @classmethod
    def tearDownClass(cls):
        shutil.rmtree(cls.temp)

    def found(self, frames, sound=None, moving=False):
        return [(where, kind) for where, kind, _ in take_check.check(frames, moving, sound)[0]]

    def test_clean_take_passes(self):
        self.assertEqual(self.found(self.clean, video.read_sound(self.temp / "clean.mp4")), [])

    def test_camera_shift_at_its_frame(self):
        move = np.float32([[1, 0, 3], [0, 1, 0]])
        frames = self.clean[:70] + [cv2.warpAffine(f, move, (1280, 720), borderMode=cv2.BORDER_REPLICATE)
                                    for f in self.clean[70:]]
        self.assertEqual(self.found(frames), [(70, "camera moved")])
        self.assertEqual(self.found(frames, moving=True), [])

    def test_frozen_frame_at_its_frame(self):
        frames = list(self.clean)
        frames[60] = frames[59]
        self.assertIn((60, "frozen frame"), self.found(frames))

    def test_dropped_frame_at_its_frame(self):
        frames = self.clean[:45] + self.clean[46:]
        self.assertEqual(self.found(frames), [(45, "jump")])

    def test_click_is_found_and_taps_are_not(self):
        found = take_check.pops(scene.sound(pop=True))
        self.assertEqual(len(found), 1)
        self.assertAlmostEqual(found[0], scene.POP_AT, delta=0.005)

    def test_a_hard_hit_that_rings_on_is_not_a_click(self):
        sound = np.zeros((video.RATE, 2), np.float32)
        n = np.arange(video.RATE // 10)
        sound[24000:24000 + len(n), :] = (0.8 * np.exp(-n / 1500) * np.sin(2 * np.pi * 300 * n / video.RATE + 1.2))[:, None]
        self.assertEqual(take_check.pops(sound), [])

    def test_a_click_in_one_channel_is_found(self):
        sound = np.zeros((video.RATE, 2), np.float32)
        sound[24000:24048, 0] = 0.35
        self.assertEqual(len(take_check.pops(sound)), 1)

    def test_a_take_too_plain_to_judge_is_not_a_pass(self):
        flat = [np.full((720, 1280, 3), 90, np.uint8)] * 12
        self.assertEqual(take_check.report(flat[:], 24, False, None), 1)

    def test_it_never_writes_over_an_input_or_claims_a_file_it_did_not_write(self):
        clip = self.temp / "clean.mp4"
        before = clip.read_bytes()
        for args in (("inbetween.py", clip, clip), ("join.py", clip, "--out", clip),
                     ("compare.py", clip, clip, "--out", clip),
                     ("align_sound.py", clip, "--at", 1, "--out", clip),
                     ("sheet.py", clip, "--out", self.temp / "no_such_folder" / "s.png"),
                     ("sheet.py", clip, "--out", self.temp / "s.png", "--at", 1, "--span", -1),
                     ("join.py", f"{clip}@1..2-3", "--out", self.temp / "j.mp4"),
                     ("align_sound.py", clip, "--at", 1, "--seconds", 0, "--out", self.temp / "a.wav")):
            done = run(*args)
            self.assertEqual(done.returncode, 2, f"{args}: {done.stdout}{done.stderr}")
            self.assertNotIn("Traceback", done.stderr, args)
        self.assertEqual(clip.read_bytes(), before)

    def test_half_way_keeps_the_thin_spoon_whole(self):
        for k in (36, 80):
            made = half_way(self.clean[k - 1], self.clean[k + 1]).astype(int)
            self.assertLess((np.abs(made - self.clean[k]).max(2) > 40).sum(), 1200, k)

    def test_plain_errors_for_outputs_and_labels(self):
        clip = self.temp / "clean.mp4"
        gone = self.temp / "no_such_folder"
        for args in (("align_sound.py", clip, "--at", 1, "--out", gone / "a.wav"),
                     ("align_sound.py", clip, "--at", 1, "--start", -1, "--out", self.temp / "a.wav"),
                     ("inbetween.py", clip, gone / "a.mp4"), ("repair.py", clip, gone / "a.mp4"),
                     ("compare.py", clip, clip, "--labels", "a", "\uc218\uc815", "--out", self.temp / "c.mp4"),
                     ("compare.py", clip, clip, "--zoom", "1,2", "--out", self.temp / "c.mp4")):
            done = run(*args)
            self.assertEqual(done.returncode, 2, f"{args}: {done.stdout}{done.stderr}")
            self.assertNotIn("Traceback", done.stderr, args)

    def test_a_panning_camera_is_not_a_failure(self):
        wide = [cv2.resize(f, (1600, 900)) for f in self.clean]
        pan = [f[90:810, k * 2:k * 2 + 1280] for k, f in enumerate(wide)]
        self.assertEqual(self.found(pan, moving=True), [])
        self.assertIn("camera moved", [kind for _, kind in self.found(pan)])

    def test_repair_leaves_nothing_and_restores_the_length(self):
        done = run("repair.py", self.temp / "take.mp4", self.temp / "fixed.mp4", "--fill-jumps")
        self.assertEqual(done.returncode, 0, done.stdout + done.stderr)
        fixed = video.read_video(self.temp / "fixed.mp4")[0]
        self.assertEqual(len(fixed), len(self.clean))  # the dropped frame is back

        def held(k):  # holding the camera still trimmed 5 px and scaled back
            return cv2.resize(self.clean[k][5:715, 5:1275], (1280, 720), interpolation=cv2.INTER_CUBIC).astype(int)

        for k in (scene.DROPPED, scene.FROZEN):
            self.assertLess(np.abs(fixed[k] - held(k)).mean(), np.abs(fixed[k] - held(k - 1)).mean())

    def test_in_between_writes_twice_minus_one(self):
        self.assertEqual(run("inbetween.py", self.temp / "clean.mp4", self.temp / "smooth.mp4").returncode, 0)
        frames, fps = video.read_video(self.temp / "smooth.mp4")
        self.assertEqual((len(frames), fps), (2 * len(self.clean) - 1, 48))

    def test_sound_moves_onto_the_moment(self):
        done = run("align_sound.py", self.temp / "clean.mp4", "--at", 0.6, "--at", 1.4,
                   "--out", self.temp / "moved.wav")
        self.assertEqual(done.returncode, 0, done.stderr)
        import soundfile
        import align_sound
        env = align_sound.envelope(soundfile.read(self.temp / "moved.wav", dtype="float32")[0])
        for t in (0.6, 1.4):
            self.assertAlmostEqual(align_sound.onset(env, t)[0], t, delta=0.01)

    def test_join_adds_the_lengths(self):
        clip = self.temp / "clean.mp4"
        done = run("join.py", clip, f"{clip}@1-2.5", "--out", self.temp / "film.mp4")
        self.assertEqual(done.returncode, 0, done.stderr)
        self.assertEqual(len(video.read_video(self.temp / "film.mp4")[0]), len(self.clean) + 36)

    def test_every_script_has_help_and_a_plain_error(self):
        for name in ("take_check.py", "repair.py", "sheet.py", "compare.py", "inbetween.py", "align_sound.py",
                     "join.py", "make_sample.py"):
            self.assertEqual(run(name, "--help").returncode, 0, name)
        missing = self.temp / "nothing.mp4"
        for args in (("take_check.py", missing), ("repair.py", missing, self.temp / "o.mp4"),
                     ("sheet.py", missing, "--out", self.temp / "s.png"),
                     ("compare.py", missing, missing, "--out", self.temp / "c.mp4"),
                     ("inbetween.py", missing, self.temp / "o.mp4"),
                     ("align_sound.py", missing, "--at", 1, "--out", self.temp / "o.wav"),
                     ("join.py", missing, "--out", self.temp / "o.mp4")):
            done = run(*args)
            self.assertEqual(done.returncode, 2, f"{args[0]}: {done.stderr}")
            self.assertNotIn("Traceback", done.stderr, args[0])


if __name__ == "__main__":
    unittest.main()
