#!/bin/sh
# What the general tools do, on a synthetic kitchen scene with four planted faults.
# Needs no Flow account. Output: out/before_after.mp4
set -eu
PY="${PYTHON:-}"
case "$PY" in /*|"") ;; */*) PY="$PWD/$PY" ;; esac  # a relative path, before we change folder
cd "$(dirname "$0")"
if [ -z "$PY" ]; then
  if [ -x .venv/bin/python ]; then PY=.venv/bin/python; else PY=python3; fi
fi
command -v ffmpeg >/dev/null || { echo "demo.sh: ffmpeg is not on PATH" >&2; exit 2; }
"$PY" -c 'import sys, cv2, numpy, soundfile; sys.exit(sys.version_info < (3, 11))' 2>/dev/null || {
  echo "demo.sh: need Python 3.11+ with requirements.txt installed (set PYTHON=/path/to/python)" >&2; exit 2; }

step() { printf '\n== %s\n' "$1"; }
step "1/5 draw a take with four faults";  "$PY" scripts/make_sample.py out/sample
step "2/5 check it (faults expected)"
if "$PY" scripts/take_check.py out/sample/take.mp4; then echo "demo.sh: the check missed the faults" >&2; exit 1; fi
step "3/5 repair it and check again";     "$PY" scripts/repair.py out/sample/take.mp4 out/sample/fixed.mp4 --fill-jumps
step "4/5 before and after, side by side"
"$PY" scripts/compare.py out/sample/take.mp4 out/sample/fixed.mp4 --labels "before: 4 faults" "after: repaired" \
  --wave --zoom 560,500,320 \
  --slow-at "1.5:left: a frame is missing, the spoon jumps" \
  --slow-at "2.5:left: a click (spike in the sound below)" \
  --slow-at "3.3:left: the picture sticks" \
  --slow-at "4.5@390,330,80:left: the camera slips 3 px (window corner)" \
  --out out/before_after.mp4
step "5/5 zoom on the faults";            "$PY" scripts/sheet.py out/sample/take.mp4 out/sample/fixed.mp4 --labels before after \
  --centre 640,470 --width 420 --at 36f --at 79f,80f --out out/faults.png
printf '\nDone. Watch out/before_after.mp4 and look at out/faults.png.\nFor ball sports there is a second demo: ball-sports/demo.sh\n'
