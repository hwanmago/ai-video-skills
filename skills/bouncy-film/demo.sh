#!/bin/sh
# ./demo.sh [film] [--fast] [--cpu]
# Build, synthesise, render and mux one film from engine/films/ (default: snooze):
# out/<film>.mp4 and out/<film>-contact.png.
# Options go to the renderer: --fast (half size), --cpu (no GPU).
set -eu
cd "$(dirname "$0")"
film=snooze
case "${1:-}" in ""|-*) ;; *) film=$1; shift ;; esac
[ -d "engine/films/$film" ] || { echo "demo.sh: there is no engine/films/$film" >&2; exit 1; }
for tool in cargo ffmpeg; do
  command -v "$tool" >/dev/null || { echo "demo.sh: $tool is not installed" >&2; exit 1; }
done
cargo build --release --manifest-path engine/Cargo.toml -p "$film"
bin=engine/target/release/$film
mkdir -p out
"$bin" sound --out "out/$film.wav"

# one part a scene, four at once; each is rendered from nothing but its times
scenes=$("$bin" parts)
echo "$scenes" | BIN=$bin FILM=$film OPTS="$*" xargs -n 3 -P 4 sh -c '"$BIN" render --from "b$1" --to "b$2" --out "out/$FILM-part$0.mp4" $OPTS'
echo "$scenes" | while read -r n _; do printf "file '%s-part%s.mp4'\n" "$film" "$n"; done > "out/$film-parts.txt"
ffmpeg -v error -y -f concat -safe 0 -i "out/$film-parts.txt" -i "out/$film.wav" -c:v copy -c:a aac -b:a 256k -movflags +faststart "out/$film.mp4"
echo "$scenes" | while read -r n _; do rm "out/$film-part$n.mp4"; done
rm "out/$film-parts.txt"
"$bin" sheet --fps 1.111111 --cols 6 --thumb 270 --out "out/$film-contact.png" "$@"
echo "done: out/$film.mp4 out/$film-contact.png"
