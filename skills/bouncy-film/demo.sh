#!/bin/sh
# Build, synthesise, render and mux the demo: out/demo.mp4 and out/contact.png.
# Options go to the renderer: --fast (half size), --cpu (no GPU).
set -eu
cd "$(dirname "$0")"
for tool in cargo ffmpeg; do
  command -v "$tool" >/dev/null || { echo "demo.sh: $tool is not installed" >&2; exit 1; }
done
cargo build --release --manifest-path engine/Cargo.toml
bin=engine/target/release
mkdir -p out
"$bin/sound" --out out/demo.wav

# four parts at once, cut on scene beats; each is rendered from nothing but its times
parts="0:11 11:22 22:33 33:44"
pids=""
n=0
for p in $parts; do
  "$bin/film" render --from "b${p%:*}" --to "b${p#*:}" --out "out/part$n.mp4" "$@" &
  pids="$pids $!"
  n=$((n + 1))
done
for pid in $pids; do wait "$pid"; done
printf "file 'part%s.mp4'\n" 0 1 2 3 > out/parts.txt
ffmpeg -v error -y -f concat -safe 0 -i out/parts.txt -i out/demo.wav -c:v copy -c:a aac -b:a 256k -movflags +faststart out/demo.mp4
rm out/part0.mp4 out/part1.mp4 out/part2.mp4 out/part3.mp4 out/parts.txt
"$bin/film" sheet --fps 1.111111 --cols 6 --thumb 270 --out out/contact.png "$@"
echo "done: out/demo.mp4 out/contact.png"
