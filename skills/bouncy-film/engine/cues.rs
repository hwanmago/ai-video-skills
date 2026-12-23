//! The one place for time. Picture and sound both include this file, so a hit can
//! never drift from the frame that shows it. Change the story by changing beats here.

/// Tempo. 0.45 s a beat is exactly 27 frames at 60 fps, so every beat lands on a frame.
pub const BEAT: f64 = 0.45;
/// Length of the film in beats (44 beats = 19.8 s).
pub const END_BEAT: f64 = 44.0;

// ---- scene boundaries (beats) ----
pub const HOOK: f64 = 0.0;
pub const BIAS: f64 = 4.0;
pub const FAN: f64 = 8.0;
pub const HATER: f64 = 16.0;
pub const COACH: f64 = 27.0;
pub const FINALE: f64 = 35.0;

// ---- moments inside the scenes (beats) ----
/// The ball hits the snooze button and the alarm stops.
pub const SMACK: f64 = 2.0;
/// It bounces off and becomes the full stop.
pub const HOOK_PERIOD: f64 = 3.0;
/// The ball lands on the word "biased" and tips it.
pub const TIP: f64 = 6.0;
/// The word "light" lets go of the line.
pub const FLOAT: f64 = 11.5;
/// The ball ends the fan's sentence.
pub const FAN_PERIOD: f64 = 13.0;
/// The tape rewinds to show the same moment again.
pub const REWIND_A: f64 = 15.25;
/// Music stops: the pause before the best joke.
pub const PAUSE: f64 = 20.0;
/// The ring lands on the pillow and the music comes back.
pub const RING: f64 = 22.0;
pub const REWIND_B: f64 = 26.25;
/// "LONGER" starts to stretch.
pub const STRETCH: f64 = 31.0;
/// The commentator sees what time it is.
pub const OH_NO: f64 = 33.0;
/// The ball smacks the alarm a second time.
pub const SMACK_AGAIN: f64 = 38.0;
/// "AGAIN." arrives.
pub const AGAIN: f64 = 39.0;
/// The ball ends the film's last sentence.
pub const LAST_PERIOD: f64 = 41.0;

/// What a cue sounds like.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Sfx {
    /// ball on a button
    Smack,
    /// ball landing as a full stop
    Plop,
    /// a word popping in
    Pop,
    /// a scene flooding with a new colour
    Flood,
    /// balloon lifting off
    Float,
    Rewind,
    /// the ring landing
    Chime,
    /// something stretching
    Stretch,
    /// the commentator's gulp
    Uhoh,
}

/// Every sound effect, at the beat the picture shows it.
pub const CUES: &[(f64, Sfx)] = &[
    (0.0, Sfx::Pop),
    (1.0, Sfx::Pop),
    (SMACK, Sfx::Smack),
    (HOOK_PERIOD, Sfx::Plop),
    (BIAS, Sfx::Flood),
    (5.0, Sfx::Pop),
    (TIP, Sfx::Plop),
    (FAN, Sfx::Flood),
    (9.0, Sfx::Pop),
    (9.5, Sfx::Pop),
    (10.0, Sfx::Pop),
    (11.0, Sfx::Pop),
    (FLOAT, Sfx::Float),
    (FAN_PERIOD, Sfx::Plop),
    (REWIND_A, Sfx::Rewind),
    (HATER, Sfx::Flood),
    (17.0, Sfx::Pop),
    (17.5, Sfx::Pop),
    (18.0, Sfx::Pop),
    (18.5, Sfx::Pop),
    (19.25, Sfx::Plop),
    (RING, Sfx::Chime),
    (22.5, Sfx::Pop),
    (23.75, Sfx::Smack),
    (REWIND_B, Sfx::Rewind),
    (COACH, Sfx::Flood),
    (28.0, Sfx::Pop),
    (28.5, Sfx::Pop),
    (30.0, Sfx::Pop),
    (30.5, Sfx::Pop),
    (STRETCH, Sfx::Stretch),
    (OH_NO, Sfx::Uhoh),
    (FINALE, Sfx::Flood),
    (35.75, Sfx::Pop),
    (36.0, Sfx::Pop),
    (36.25, Sfx::Pop),
    (SMACK_AGAIN, Sfx::Smack),
    (38.5, Sfx::Pop),
    (AGAIN, Sfx::Flood),
    (LAST_PERIOD, Sfx::Plop),
    (42.0, Sfx::Pop),
];
