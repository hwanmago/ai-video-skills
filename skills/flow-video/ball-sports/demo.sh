#!/bin/sh
# Optional: replace the ball in a ball sport take, shown on a synthetic tennis court.
# Output: ../out/ball/before_after.mp4
set -eu
PY="${PYTHON:-}"
case "$PY" in /*|"") ;; */*) PY="$PWD/$PY" ;; esac  # a relative path, before we change folder
cd "$(dirname "$0")"
if [ -z "$PY" ]; then
  if [ -x ../.venv/bin/python ]; then PY=../.venv/bin/python; else PY=python3; fi
fi
command -v ffmpeg >/dev/null || { echo "demo.sh: ffmpeg is not on PATH" >&2; exit 2; }
"$PY" -c 'import sys, cv2, numba, numpy, scipy, soundfile; sys.exit(sys.version_info < (3, 11))' 2>/dev/null || {
  echo "demo.sh: need Python 3.11+ with ball-sports/requirements.txt installed (set PYTHON=/path/to/python)" >&2; exit 2; }

OUT=../out/ball
CLIP=$OUT/sample/clip.json
step() { printf '\n== %s\n' "$1"; }
step "1/5 draw the court clip";           "$PY" make_court_sample.py "$OUT/sample"
step "2/5 replace the ball";              "$PY" composite.py "$CLIP" "$OUT/run"
step "3/5 put the hits on the frames";    "$PY" align_contacts.py "$CLIP" "$OUT/run/sound.wav"
step "4/5 in-between frames and before/after (in parallel)"
"$PY" before_after.py "$CLIP" "$OUT/run" "$OUT/before_after.mp4" &
side=$!
"$PY" inbetween_ball.py "$CLIP" "$OUT/run" --audio "$OUT/run/sound.wav"
wait "$side"
step "5/5 close-ups of every contact";    "$PY" contact_sheet.py "$CLIP" "$OUT/contacts.png" --frames "$OUT/run/frames"
printf '\nDone. Watch %s/before_after.mp4, then look at %s/contacts.png.\n' "$OUT" "$OUT"
