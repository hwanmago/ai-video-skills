//! "The last slice", a nature documentary. Picture and sound both read this file.
//!
//! | beats | seconds | shot | on screen |
//! |---|---|---|---|
//! | 0-7   | 0.0-3.5   | wide: the box at dusk        | "Here we see / the last slice." |
//! | 7-14  | 3.5-7.0   | close: a hand comes down     | "He is not hungry." "He says." |
//! | 14-21 | 7.0-10.5  | from above: two polite hands | "No, you have it." "No, YOU have it." |
//! | 21-25 | 10.5-12.5 | very close: silence          | nothing, two crickets |
//! | 25-28 | 12.5-14.0 | the tug                      | "MINE." "MINE." |
//! | 28-33 | 14.0-16.5 | low angle: the dog           | "The apex / predator." |
//! | 33-39 | 16.5-19.5 | wide again: one olive        | "Here we see / the last olive." |
use crate::tune::fx;
use sound::sfx::Sfx;

/// 120 BPM: one beat is exactly 30 frames at 60 fps.
pub const BEAT: f64 = 0.5;
pub const END_BEAT: f64 = 39.0;

// ---- shots (beats) ----
pub const DUSK: f64 = 0.0;
pub const APPROACH: f64 = 7.0;
pub const STANDOFF: f64 = 14.0;
pub const PAUSE: f64 = 21.0;
pub const TUG: f64 = 25.0;
pub const DOG: f64 = 28.0;
pub const END: f64 = 33.0;

// ---- moments (beats) ----
/// The slice opens its eyes.
pub const WAKE: f64 = 5.0;
/// The hand's shadow crosses the box and hides the first cut.
pub const SHADOW: f64 = 6.25;
/// The hand stops, as if it had not been reaching at all.
pub const FREEZE: f64 = 10.6;
/// Caught: the hand whips out and the camera follows it.
pub const CAUGHT: f64 = 13.4;
/// Left hand pushes the slice across.
pub const PUSH_A: f64 = 16.0;
/// Right hand pushes it back.
pub const PUSH_B: f64 = 19.0;
/// Both hands let go; focus racks to the slice.
pub const LET_GO: f64 = 20.25;
/// Both hands strike at once and the music comes back.
pub const STRIKE: f64 = 25.0;
/// The cheese snaps and the slice flies.
pub const SNAP: f64 = 27.5;
/// The dog's jaws close.
pub const CHOMP: f64 = 29.5;
/// The tongue starts to cross the lens; it covers everything at `END`.
pub const LICK: f64 = 32.4;
/// A hand comes down for the olive.
pub const AGAIN: f64 = 36.75;

/// Every sound effect, at the beat the picture shows it.
pub const CUES: &[(f64, Sfx)] = &[
    (0.5, Sfx::Own(fx::wood_low)),
    (2.5, Sfx::Own(fx::wood)),
    (3.0, Sfx::Own(fx::wood)),
    (3.5, Sfx::Own(fx::wood_high)),
    (WAKE, Sfx::Own(fx::blink)),
    (SHADOW, Sfx::Own(fx::whoosh_low)),
    (8.0, Sfx::Own(fx::wood_low)),
    (8.4, Sfx::Own(fx::wood)),
    (8.8, Sfx::Own(fx::wood)),
    (9.3, Sfx::Own(fx::growl)),
    (FREEZE, Sfx::Own(fx::squeak)),
    (11.25, Sfx::Own(fx::wood)),
    (11.75, Sfx::Own(fx::wood_high)),
    (CAUGHT, Sfx::Own(fx::whoosh)),
    (14.5, Sfx::Own(fx::wood_low)),
    (PUSH_A, Sfx::Own(fx::slide)),
    (17.0, Sfx::Own(fx::wood)),
    (17.9, Sfx::Own(fx::wood_high)),
    (PUSH_B, Sfx::Own(fx::slide_back)),
    (LET_GO, Sfx::Own(fx::whoosh_low)),
    (22.0, Sfx::Own(fx::cricket)),
    (23.5, Sfx::Own(fx::cricket)),
    (STRIKE, Sfx::Own(fx::slam)),
    (25.5, Sfx::Own(fx::slam)),
    (26.0, Sfx::Own(fx::stretch)),
    (SNAP, Sfx::Own(fx::snap)),
    (28.0, Sfx::Own(fx::rise)),
    (CHOMP, Sfx::Own(fx::chomp)),
    (30.0, Sfx::Own(fx::wood_low)),
    (30.5, Sfx::Own(fx::wood)),
    (31.25, Sfx::Own(fx::chew)),
    (LICK, Sfx::Own(fx::lick)),
    (33.75, Sfx::Own(fx::wood_low)),
    (34.5, Sfx::Own(fx::wood)),
    (35.0, Sfx::Own(fx::wood)),
    (35.5, Sfx::Own(fx::wood_high)),
    (36.25, Sfx::Own(fx::blink)),
    (AGAIN, Sfx::Own(fx::whoosh_low)),
    (38.0, Sfx::Own(fx::squeak)),
];
