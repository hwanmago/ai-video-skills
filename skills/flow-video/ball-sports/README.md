# Optional: replace the ball on a court

For ball sports where the generated ball vanishes, doubles or passes through a racket. It erases that ball and draws one that obeys gravity, drag and spin, leaves the racket at the contacts you mark, and bounces in the court. **Built for tennis**: court size, net and ball are in `sport.py`. Locked 16:9 camera only, yellow ball.

```sh
../.venv/bin/pip install -r requirements.txt   # once, from this folder
./demo.sh          # a drawn court with a wrong ball; output in ../out/ball/
```

## Your own take: write `clip.json`

```json
{
  "video": "take.mp4",
  "output_fps": 30,
  "frames": [12, 239],
  "court": [{"point": "near_baseline_singles_left", "image": [212, 640]}],
  "contacts": [
    {"frame": 23, "side": "near", "racket": [898, 88]},
    {"frame": 58, "side": "far", "racket": [713, 163], "bounce_share": 0.62}
  ]
}
```

- `court`: at least six points you can see, by name (see `LANDMARKS` in `sport.py`), with their pixel position.
- `contacts`: the frame of every hit, in order, near and far alternating, and the middle of the strings.
- Optional per contact: `"bounce": [u, v]` to land the ball on a spot such as a line, `"bounce_share"` (how far into the flight it bounces), `"feet"`.
- Optional: `"crop"`, `"clean_plate": {"image": "empty.png", "box": [x, y, w, h]}` when someone stood still so long that they remain in the empty background.

Then:

```sh
python3 camera.py clip.json --overlay court.png   # do the drawn lines sit on the real ones?
python3 flight.py clip.json                       # speeds, net heights, bounces
python3 composite.py clip.json out
python3 align_contacts.py clip.json out/sound.wav
python3 inbetween_ball.py clip.json out --audio out/sound.wav
python3 contact_sheet.py clip.json out/contacts.png --frames out/frames
```

Look at every contact in the sheet. Speeds of roughly 90 to 140 km/h and 1 to 2.5 m over the net look right.

## Limits

- On the one real take tried, the camera fit and contacts worked, and some legs needed a bounce that keeps more speed than a real court gives (the tool warns).
- Where the generated ball overlapped a racket, strings can come out smeared or partly lost; a hand-tuned version with fixes written for that one take looked cleaner.
- It does not paint out invented logos or other marks.
- Another ball sport needs new constants in `sport.py`, a new court drawing and new colour ranges in `ball.py`. None has been tried.
