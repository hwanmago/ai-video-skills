# Writing the prompt

The pictures already say what things look like. The prompt says **what happens, when, and what must not happen.**

## Parts, in order

| Part | Example | Why it is there |
|---|---|---|
| Camera | "Locked tripod framing from the starting image. Zero camera movement, zoom, pan or tilt." or one named move | Without it the camera drifts. Say a move only if you want one |
| Take | "One single unbroken 10 second take, no cuts, no slow motion, real-time speed." | Stops the model inserting cuts and slow motion |
| Who and what | one sentence, matching the pictures | Ties the words to the right person |
| The action, described | the whole shape of the movement, start to finish | "Pours the tea" gives a wrist movement; describing shoulder, arm and hand gives the movement |
| Never | "Never a short arm-only push" | Names the lazy version you expect |
| Timing by the second | "second 0.6 he lifts the pot, second 3.5 the tea starts, second 8 he sets it down" | Spreads the action over the whole clip and makes the sound times predictable |
| How things behave | "The tea flows from the spout into the cup. It never passes through the cup." | Names the physics that usually breaks |
| Sound | "Quiet room, the sound of pouring, one soft clink. No music, no voices." | Otherwise you may get music or speech |
| Leave out | "Plain clothes without any logo or lettering." | The model likes to invent brand marks |

If something must be in the picture for the action to make sense (a ball in a ball game), ask for it even if you will replace it later: people then move in answer to it.

## Three example prompts

None of these three has been run. They show the shape; expect to adjust them.

**A product on a table** (not run)

```text
Locked tripod framing from the starting image. No camera movement. One single unbroken 8 second take, real-time speed. A matte black water bottle stands on a wet stone slab. Seconds 0 to 3: drops of water gather and one runs down the bottle. Seconds 3 to 6: a hand enters from the right, takes the bottle firmly around the middle and lifts it straight up. Seconds 6 to 8: the ring of water left on the stone stays. The hand never passes through the bottle. Sound: dripping water, one soft scrape on stone, no music, no voices. No text or logos anywhere.
```

**A person working with their hands** (not run)

```text
Locked overhead framing from the starting image. No camera movement. One single unbroken 10 second take, no cuts, real-time speed. Two hands knead one round of dough on a floured wooden board. Every push uses the heels of both hands, stretches the dough away, then folds it back and turns it a quarter turn. Pushes at seconds 1, 4 and 7; at second 9.5 the hands rest beside the finished round. The dough keeps its amount; fingers stay five per hand. Sound: soft thumps of dough on wood, quiet kitchen, no music, no voices. No lettering.
```

**A street scene with a moving camera** (not run)

```text
One single unbroken 10 second take, real-time speed. The camera walks forward slowly and steadily at head height, without turning, from the starting image to the ending image. An invented narrow street after rain at dusk: two people with umbrellas walk away from the camera, a cyclist crosses at second 5, reflections move on the wet ground. Signs are blank coloured panels with no letters. Sound: light rain, a bicycle bell at second 5, distant steps, no music, no voices.
```

For a moving camera, check the take with `take_check.py --moving-camera`.
