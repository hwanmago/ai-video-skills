# Motion

| Measure | Target | In the demo |
|---|---|---|
| tempo | 133.33 BPM (0.45 s, 27 frames) | same |
| nearly still frames (`pace.py` still) | under 2 %, not counting one planned pause | 0.0 % |
| picture that changes per frame, median (`pace.py` area) | 7 % or more | 12 % |
| camera framings | at least 4 | 6 |
| springs with the same two values in one scene | 2 at most (a test) | 2 at most |

These are floors. Random wobble passes them and looks worse than stillness: every movement needs
a cause in the story.

## Weights

Give each thing its own weight. `Spring::settle(damping, seconds)`: lower damping bounces more,
more seconds is heavier.

| Weight | How it moves | Values in the demo |
|---|---|---|
| light (bubbles, balloon, hearts, letters of a soft word) | overshoots and drifts | 0.28-0.36, 0.5-0.8 s |
| body (the narrator, a ball-like prop) | wind-up with `act()`, one clear overshoot | 0.42-0.45, 0.6-0.8 s |
| heavy (card, ending panel) | starts slowly (`in_quad`, `in_cubic`), one small bounce | 0.62-0.7, 0.75-0.8 s |
| machine (the coach's arrow, tick and panel) | crisp, almost no overshoot | 0.66-0.8, 0.2-0.4 s |
| impact | falls with `in_cubic`, then `spring::hit` squashes it | 2.4-3.4 Hz, decay 6-10 |
| secondary (tag, cap, cable, curtain) | follows its owner 30-80 ms late | `step(age - 0.08)`, `sin(t - lag)` |

Words arrive by meaning (`kit::Arrive`): `Rise` floats up, `Drop` falls and squashes, `Snap`
slides in like a machine, `Flop` tips over. Letters follow each other by 35 ms.

## Every move

- Anticipation (`in_back`, `act()`), action, overshoot, settle. No linear moves.
- Exits are faster than entrances: in 0.4 to 0.8 s, out 0.25 to 0.3 s with `in_back`.
- Every hit lands on a beat frame. Put the time in `cues.rs` and use it for picture and sound.

## Nothing holds still

- A camera under every scene (`camera.rs`): `drift` for a hand-held float, a slow push during a
  hold, `shaken` on a hit. `layer(canvas, depth)` moves the background less than the subject and
  the foreground more.
- The world keeps going: turning rays, dots that ring from each hit and pulse on the beat,
  breathing, blinking, cloth and cables that follow late.
- While a line is read, its words stay put and the world around them moves.

## Cuts

Every cut is caused by something in the picture, and no two are alike. The demo: the clock is
thrown into the lens; the camera whips up after the narrator's leap; a blanket is pulled over the
lens; a ring rolls open into the next scene; the old picture drops out of frame; a button floods
its colour out. `film::scene::Enter` has the engine-level ones.

## Words that act

The whole shape acts, and the world reacts: a light word lifts the bubble until it tears free
(`goo::strand`, `soft::Soft`), a sleepy word sags and drips, a heavy word falls from above and
shakes the camera, a long word grows and shoves the card out of its way.

## Technical

- Fast moves get motion blur by averaging several moments, like a camera shutter. While text is
  read the shutter is nearly closed, or the letters smear.
- Every frame depends on its time only (no simulation state), so any frame renders alone and
  parts render in parallel.
