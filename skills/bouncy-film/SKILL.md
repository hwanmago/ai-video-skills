---
name: bouncy-film
description: Make a bouncy, funny, beat-locked vertical film (9:16, 1080x1920, 60 fps) from code alone, with words that act out their meaning, a ball that ends sentences and a synthesised soundtrack. Use when someone asks for a short promo, explainer, announcement or comedy clip on any subject with kinetic type, springs and a beat, and no live footage is needed.
---

# Bouncy film

Words act out what they say, a ball lands on the beat to end sentences, and springs overshoot.
Bouncy does not mean wobbling: while a line is being read its words stay put, and the world around
them keeps moving.

It works for any subject. The demo (`./demo.sh`) is a 19.8 s film about hitting snooze, told
three different ways. Copy it, then replace its story with yours. It cannot make live action.

## Needs

Rust (stable), ffmpeg, Python 3 with numpy (only for the movement check). The first build
downloads Skia's prebuilt library through the `skia-safe` crate.

## Make a film

1. **Find the joke before drawing.** One ordinary moment, told several ways. Read
   [references/story.md](references/story.md). Without the contrast it is a feature list.
2. **Write the beat table** in [engine/cues.rs](engine/cues.rs): scene starts, the moments, and
   the sound cues. Picture and sound both read this file, so they cannot drift.
3. **Write the scenes** in `engine/film/src/scenes/`, one file per scene. Colours and the font
   are in `engine/film/src/theme.rs`.
4. **Look, then fix.** `./demo.sh --fast`, then open `out/contact.png` and a few full-size
   stills. Run the checks in [references/checking.md](references/checking.md).
5. **Render** with `./demo.sh`. The film is `out/demo.mp4`.

## Change one line

Each spoken line is a list of `(word, beat)` pairs in its scene file. In
`engine/film/src/scenes/coach.rs`:

```rust
let laid = kit::layout(ctx, &[&[("Great", 28.0), ("form.", 28.5)]], &s);
```

Change the words, keep or move the beats. The block shrinks to fit the bubble. If a beat moves,
move its `Sfx::Pop` entry in `cues.rs` too.

## Change or add a scene

A scene is one struct with `draw(canvas, t, ctx)`: paint 1080x1920 for film time `t` in
seconds, using nothing but `t`. Register it in the table in `scenes/mod.rs` with its start and
end beats; the table must cover the film with no gap. `motion(t)` returns how fast things move
in px per frame and sets the motion blur. `enter()` says how the scene takes over from the one
before it (see "Cuts" in [references/motion.md](references/motion.md)).

The smallest scene:

```rust
pub struct Card;
impl Scene for Card {
    fn draw(&self, c: &Canvas, t: f32, ctx: &Ctx) {
        fx::ground(c, theme::PINE, theme::alpha(theme::MINT, 0.4), t, None);
        let k = spring::Spring::settle(0.45, 0.6).step(t - b(35.0));
        Camera::default().drift(t, 1.0, 1.0).apply(c);
        c.translate((540.0, 900.0));
        c.scale((k, k));
        ctx.fonts.black(200.0, "Hello").draw_mid(c, 0.0, 0.0, &theme::fill(theme::CREAM));
    }
}
```

| You want | Use |
|---|---|
| words arriving on beats, by weight | `kit::layout` then `kit::say`, `kit::Arrive` |
| a soft bubble that sags, lifts and wobbles | `soft::Soft`, `kit::bubble` |
| drips, strands that tear, splashes | `goo::draw`, `goo::strand` |
| speaker, header, blanket over the lens | `kit::speaker`, `kit::header`, `kit::blanket` |
| camera float, push, shake, depth | `camera::Camera` |
| bounce, wind-up, impact | `spring::Spring`, `spring::hit`, `spring::kick`, `ease::*` |
| a ball that lands exactly on a beat | `ball::drop_in`, `ball::fly` |
| glass | `glass::pane` |
| dot ground, rays, glow, confetti | `fx::ground`, `fx::rays`, `fx::glow`, `fx::confetti` |

## Render commands

```sh
engine/target/release/film still  --t b12 --out out/a.png
engine/target/release/film sheet  --from b0 --to b16 --fps 4 --out out/s.png
engine/target/release/film render --from b0 --to b44 --out out/v.mp4
```

`--cpu` renders without a GPU (the only path outside macOS), `--fast` renders half size.

## Craft

- [Story and beats](references/story.md)
- [Text and layout](references/text-layout.md)
- [Motion](references/motion.md)
- [Glass and dots](references/glass-dots.md)
- [Sound](references/sound.md)
- [Narration and words on screen](references/narration.md)
- [Checking](references/checking.md)
