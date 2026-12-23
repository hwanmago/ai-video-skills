# Text and layout

Sizes are for 1080x1920. In a 1920x1080 film the same type sizes hold; the safe area and the
top bar below are for vertical feeds only.

## Type

| Use | Size in px | Why |
|---|---|---|
| a phrase on its own | 120-190 or more | readable at arm's length on a phone |
| main speech bubble | 74-110 or more | the line is the hero, not the bubble |
| chat messages, tags | 44-46 or more | smaller blurs after video compression |
| anything at all | 34 minimum | below that it is decoration |

- One typeface per line. Mixing faces inside a line looks like a font failed to load.
- Display tracking: English -2.5 % of the size (the demo uses -2 %), Korean -3.5 %, Japanese
  -1 %. Default tracking looks loose at these sizes.
- Never break inside a word, never leave one word alone on a last line.
- Words appear one at a time, on the voice if there is one, else on the beat. Only the word
  being said is marked. Marking more than one loses the reading order.
- Letters scattered for a joke must still read as one word at a glance.
- Give a line about a beat per word on screen, and keep it at least 1.5 beats (0.65 s) after its
  last word. The line that carries the joke gets 2 beats or more.

## Layout

- Keep what must be read inside x 64-1016, y 256-1540. Feed apps cover the rest with buttons and
  captions. Decoration may cross the line.
- Top bar: x 64-1016, y 264-368. An app icon there is 72 px, its mark about 58 % of the tile
  height with air on every side.
- Spacing only 8, 12, 16, 24, 32, 48, 72, and one left edge. Free spacing reads as accidental.
- Draw icons as one set. An icon beside a tag is 1.05 x cap height tall, 0.38 x font size away,
  centred on the middle of the capitals.
- Speech bubble padding: 44 sides, 36 top, 40 bottom; corner radius 52, the speaking corner 16
  (or a tail).
- Do not leave the lower half empty. Overlap the bubble with the picture if needed.

## Colour

A warm paper, a near-black ink, one hot accent and one cool accent. The demo's are in
the film's `palette.rs`. Give each scene one main colour, so a cut reads at once.

Tell kinds apart by lightness and weight, not only hue, or they merge for colour-blind viewers
and in a small preview.

| Voice | Material | Motion |
|---|---|---|
| warm, on your side | pale glass, ink text | floats up lightly |
| sharp, teasing | dark glass, light text | drops with a thud |
| exact, coaching | solid cool colour, white text | straight and fast |
| foreign language | soft tinted glass | rolls in |
