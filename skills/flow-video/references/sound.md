# Sound

Flow videos come with sound. Ask for the sound you want in the prompt and say "no music, no voices" unless you want them.

- **Effects** (hits, steps, taps): use the take's own. They are already close to the picture.
- **Music:** make a separate video in Flow whose prompt asks for the music, and use its sound. Or use music you have the right to use.
- **Voice:** add it in your editor. This skill has no text to speech.

To put a sound exactly on its frame, find the frame with `sheet.py`, then:

```sh
python3 scripts/align_sound.py take.mp4 --at 0.80 --at 1.93 --out fixed.mp4
```

`--at` is where each sound belongs, in seconds. To play a take faster (24 fps footage played at 30 fps is 1.25 times), use `--speed 1.25 --out sound.wav` and put that under the faster picture.

`take_check.py` flags only clicks that stand alone, with quiet right before and after. A click inside loud sound slips through, and it does not judge loudness or whether the sound fits. Listen once.
