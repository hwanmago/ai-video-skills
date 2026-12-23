# Choosing between takes

Measure first, then look.

```sh
python3 scripts/take_check.py take-a.mp4            # locked camera
python3 scripts/take_check.py take-a.mp4 --moving-camera
python3 scripts/sheet.py take-a.mp4 take-b.mp4 --out sheet.png
python3 scripts/sheet.py take-a.mp4 --out touch.png --at 3.6 --centre 640,400 --width 320
python3 scripts/compare.py take-a.mp4 take-b.mp4 --out both.mp4
```

Zoom in on every moment where two things touch: a hand on a cup, a foot on the ground, a racket on a ball. Three frames before and after.

Reject a take when:

- the camera moved although it was told not to (an accepted take measured 0.10 px);
- something changes number: two rackets, a sixth finger, a cup that splits;
- something passes through something else, or comes loose from the hand holding it;
- feet slide;
- the action is a smaller version of what the pictures show;
- the order of events is wrong.

A "jump" from the check means: look there. A very fast swing and a skipped frame can measure the same.

If both results fail for the same reason, change the pictures or the prompt before paying for another pair.
