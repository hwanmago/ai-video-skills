# Checking

```sh
./demo.sh <film>                            # out/<film>.mp4 and out/<film>-contact.png
python3 scripts/pace.py out/<film>.mp4      # still frames, moving area, big changes
ffmpeg -i out/<film>.mp4 -af ebur128=peak=true -f null -   # loudness and true peak
cargo test --release --manifest-path engine/Cargo.toml   # every film: beats, springs, frame count
```

Then look. Numbers cannot tell you whether it is any good.

- Contact sheet: does each row look different from the last? Is anything cut off, overlapping,
  or outside x 64-1016, y 256-1540 (vertical films)?
- Full-size stills at every punchline: can you read it on a phone? Does the joke work with the
  sound off?
- Strips of every cut and every key word at 15 fps
  (`ffmpeg -ss 3.2 -t 1.6 -i out/<film>.mp4 -vf "fps=15,scale=216:-2,tile=8x3" -frames:v 1 s.png`):
  is there a wind-up and an overshoot, and does the word do what it says?
- Watch it once at full speed. Is any line gone before you finished reading it?
- Ask someone who has not seen it what happened.

`pace.py` measures movement, not quality. A film of flashing noise would pass it.

Before you publish your own film or fork, search the files, the git history and the image and
video metadata for names and local paths that should stay private.
