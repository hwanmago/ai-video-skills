# Sound

`engine/sound` and the film's `tune.rs` write the whole track from sines and noise: no samples,
so no licence problem.

- A bright, short hook, a firm kick and bass, claps and a shaker. Write your own tune
  (`tune.rs`); do not imitate a known one.
- Each screen event gets its own effect, two or three layers, panned toward where it happens.
  One layer sounds thin on a phone speaker.
- Cut the music completely for the best joke and bring it back loud on the next beat.
- Leave the lead melody out while a line is being read.
- If there is a voice, keep it at least 9 dB above music plus effects in 300-4000 Hz.
- Aim for about -10 LUFS integrated for social feeds (the demo sits at -12), true peak at or
  under -1 dBTP. Higher peaks distort after the platform re-encodes.

Effects live in the film's `cues.rs` as `(beat, kind)`. A test checks that each one starts within one
picture frame of its beat. Run it with `cargo test --release --manifest-path engine/Cargo.toml`.

An agent cannot hear. Say that the sound was only measured, and have a person listen.
