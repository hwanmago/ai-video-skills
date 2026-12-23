# Editing shots into one film

```sh
python3 scripts/join.py wide.mp4 hands.mp4@1.0-3.5 end.mp4@0-2 --out film.mp4
```

- Cut between shots, not inside an action. A skipped or repeated piece of one movement shows at once.
- One wide take can give several shots: crop into it for a closer view (use 4K, or the crop is soft). Change the framing at a cut, not by drifting.
- For pace without breaking the movement, play 24 fps footage at 30 fps (1.25 times) and use short shots, around half a second to two seconds. No slow motion unless the story needs it.
- When the picture pans or follows someone at 60 fps, the footage must also be 60 fps (`inbetween.py`), or the person shakes by tens of pixels.
- Titles, logos, interface and subtitles belong to your editor, never to Flow.
- A vertical version: crop from the wide master. Do not crop a watermark away; if it would fall outside the frame, keep the wide version.
- Say that the footage is generated.
