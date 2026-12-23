"""The optional ball tools. Run with: python -m unittest discover -s tests"""
import json
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

import numpy as np

ROOT = Path(__file__).resolve().parents[1]
sys.path[:0] = [str(ROOT / "ball-sports"), str(ROOT / "scripts")]

import ball  # noqa: E402
import camera as camera_mod  # noqa: E402
import cli  # noqa: E402
import clipfile  # noqa: E402
import composite  # noqa: E402
import flight as flight_mod  # noqa: E402
import physics  # noqa: E402
import sport  # noqa: E402


class Flight(unittest.TestCase):
    """Worked by hand, without drag and spin."""

    def test_vacuum_flight_matches_the_formula_within_1cm(self):
        p, v = np.array([0.0, 3.0, 0.0]), np.array([2.0, 4.0, -10.0])
        path, _ = physics.fly(p, v, np.zeros(3), 1.0, 1000, 0.0)
        t = np.arange(len(path))[:, None] / 1000
        formula = p + v * t + 0.5 * np.array([0, -sport.GRAVITY, 0]) * t * t
        self.assertEqual(len(path), 1001)
        self.assertLess(np.linalg.norm(path - formula, axis=1).max(), 0.01)

    def test_bounce_height_is_restitution_squared(self):
        drop = 2.0
        path, bounces = physics.fly(np.array([0.0, drop, 0.0]), np.zeros(3), np.zeros(3), 1.5, 2000, 0.0)
        after = path[int(bounces[0, 0] * 2000) + 1:, 1]
        fall, rise = drop - sport.BALL_RADIUS, after.max() - sport.BALL_RADIUS
        self.assertAlmostEqual(rise / fall, sport.RESTITUTION ** 2, delta=0.01)

    def test_drag_and_topspin_shorten_the_flight(self):
        p, v = np.array([0.0, 1.0, 0.0]), np.array([0.0, 4.0, -25.0])
        free, _ = physics.air(p, v, np.zeros(3), 0.6, 1000, 0.0)
        real, _ = physics.air(p, v, physics.topspin(v, 200), 0.6, 1000, 1.0)
        self.assertLess(abs(real[-1, 2]), abs(free[-1, 2]))
        self.assertLess(real[-1, 1], free[-1, 1])


class Sample(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.dir = ROOT / "out" / "ball" / "sample"
        if not (cls.dir / "clip.json").is_file():
            subprocess.run([sys.executable, ROOT / "ball-sports" / "make_court_sample.py", cls.dir], check=True)
        cls.truth = json.loads((cls.dir / "truth.json").read_text())
        cls.clip = clipfile.Clip(cls.dir / "clip.json")
        cls.frames = cls.clip.read_frames()
        cls.camera, cls.plate, cls.flight = flight_mod.build(cls.clip, cls.frames)

    def test_camera_within_2_percent_of_the_true_one(self):
        focal, height, distance, tilt, offset, yaw = self.camera.params
        true = self.truth["camera"]
        for got, want in ((focal, true[0]), (height, true[1]), (distance, true[2]), (tilt, true[3])):
            self.assertLess(abs(got / want - 1), 0.02)
        self.assertLess(abs(offset - true[4]), 0.02 * true[2])
        self.assertLess(abs(yaw - true[5]), 0.005)

    def test_flight_passes_through_every_contact(self):
        for point, t, c in zip(self.flight.points, self.flight.times, self.clip.contacts):
            seen = self.camera.project(self.flight.at(t))[0]
            self.assertLess(np.linalg.norm(seen - c["racket"]), 1.0)
            before = [leg for leg in self.flight.legs if leg["start"] < t - 1e-6][-1]
            self.assertLess(np.linalg.norm(before["path"][-1] - point), sport.BALL_RADIUS)

    def test_contacts_are_close_to_where_they_were_drawn(self):
        for point, want in zip(self.flight.points, self.truth["contacts"]):
            self.assertLess(np.linalg.norm(point - want), 0.6)

    def test_every_bounce_is_inside_the_court(self):
        for leg in self.flight.legs:
            x, y, z = leg["bounce"]
            self.assertLess(abs(x), sport.SINGLES, leg["label"])
            self.assertLess(abs(z), sport.BASELINE, leg["label"])
            self.assertAlmostEqual(y, sport.BALL_RADIUS)

    def test_a_marked_bounce_lands_on_the_line(self):
        x, _, z = self.flight.legs[2]["bounce"]
        self.assertAlmostEqual(z, sport.SERVICE, delta=0.05)
        self.assertAlmostEqual(x, -0.7, delta=0.05)

    def test_the_ball_is_on_screen_in_every_frame(self):
        for k in range(self.clip.count):
            u, v = self.camera.project(self.flight.at(k / self.clip.fps))[0]
            self.assertTrue(0 <= u < 1280 and 0 <= v < 720, f"frame {k}: {u:.0f},{v:.0f}")

    def test_pixels_away_from_the_old_and_new_ball_are_untouched(self):
        for k in range(0, self.clip.count, 7):
            frame = self.frames[k]
            racket, sign = composite.racket_near(self.clip, k, 1.0)
            path = ball.exposure(self.flight, k / self.clip.fps, self.clip.fps)
            result, _, _, changed = composite.compose(frame, self.plate, self.camera, path, racket, sign)
            self.assertTrue(np.array_equal(result[~changed], frame[~changed]))
            # independent of the mask: whatever differs is near a ball we know about
            yy, xx = np.nonzero((result != frame).any(2))
            spots = self.truth["wrong_balls"][k] + list(self.camera.project(path))
            spots += list(self.camera.project([[p[0] - 1.3 * p[1], 0, p[2] + 0.1 * p[1]] for p in path]))
            near = np.zeros(len(yy), bool)
            for u, v in spots:
                near |= np.hypot(xx - u, yy - v) < 45
            self.assertTrue(near.all(), f"frame {k}: {int((~near).sum())} pixels changed far from any ball")


class Loading(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        Sample.setUpClass()

    def load(self, change):
        data = json.loads((ROOT / "out" / "ball" / "sample" / "clip.json").read_text())
        data["video"] = str(ROOT / "out" / "ball" / "sample" / "sample.mp4")
        change(data)
        with tempfile.TemporaryDirectory() as folder:
            path = Path(folder) / "clip.json"
            path.write_text(json.dumps(data, indent=1))
            return clipfile.Clip(path)

    def assert_rejected(self, change, words):
        with self.assertRaises(cli.InputError) as caught:
            self.load(change)
        self.assertRegex(str(caught.exception), words)

    def test_contacts_out_of_order_name_the_line(self):
        self.assert_rejected(lambda d: d["contacts"][2].update(frame=40), r"line \d+: contact 3: frame 40")

    def test_contacts_must_alternate(self):
        self.assert_rejected(lambda d: d["contacts"][1].update(side="near"), r"contact 2.*alternate")

    def test_missing_video(self):
        self.assert_rejected(lambda d: d.update(video="nowhere.mp4"), "video not found")

    def test_unknown_court_point(self):
        self.assert_rejected(lambda d: d["court"][0].update(point="middle"), "unknown name")


if __name__ == "__main__":
    unittest.main()
