//! The one place for time in "Reply all". Picture and sound both read it.
//!
//! Beat sheet (120 BPM, 0.5 s a beat, 38 beats = 19 s):
//!
//! | beats | scene   | what happens |
//! |-------|---------|--------------|
//! | 0-8   | morning | a quiet desk; "Cake in the kitchen!"; a tiny "Thanks!" is typed |
//! | 8-14  | click   | the cursor drifts to the wrong button; click; a silent pause |
//! | 14-18 | race    | the camera whips right and pulls back: one mail, 412 inboxes |
//! | 18-26 | letters | "Please remove me from this list." then "STOP REPLYING ALL" |
//! | 26-31 | wave    | the pile is a wave; "Me too!", "Me three!"; the cursor surfs, then sinks |
//! | 31-38 | ending  | buried desk; IT says all fixed; one more tiny "Thanks!"; click |
use sound::sfx::Sfx;
use crate::tune;

/// Tempo. 0.5 s a beat is exactly 30 frames at 60 fps.
pub const BEAT: f64 = 0.5;
pub const END_BEAT: f64 = 38.0;

// ---- scene boundaries (beats) ----
pub const MORNING: f64 = 0.0;
pub const CLICKING: f64 = 8.0;
pub const RACE: f64 = 14.0;
pub const LETTERS: f64 = 18.0;
pub const WAVE: f64 = 26.0;
pub const ENDING: f64 = 31.0;

// ---- moments (beats) ----
/// The first mail lands on the screen.
pub const DING: f64 = 2.0;
/// "Thanks!" is typed, a letter every quarter beat.
pub const TYPE: f64 = 4.0;
/// The cursor starts for the buttons.
pub const DRIFT: f64 = 8.5;
/// The wrong button goes down.
pub const CLICK: f64 = 11.0;
/// The silence after it.
pub const PAUSE: f64 = 11.25;
/// "Sent to 412 people."
pub const SENT: f64 = 12.0;
/// The replies start to arrive.
pub const FIRST_REPLY: f64 = 16.0;
/// The first letter's words.
pub const REMOVE: f64 = 18.5;
/// Its "To: Everyone" stamp.
pub const STAMP_1: f64 = 20.5;
/// "me" tries to leave.
pub const ESCAPE: f64 = 21.25;
/// "STOP" falls.
pub const STOP: f64 = 22.0;
pub const REPLYING: f64 = 22.75;
pub const ALL: f64 = 23.25;
pub const STAMP_2: f64 = 24.0;
pub const ME_TOO: f64 = 26.75;
pub const ME_THREE: f64 = 28.0;
/// The cursor loses its board.
pub const WIPEOUT: f64 = 29.25;
/// The wave breaks on the lens.
pub const CRASH: f64 = 30.5;
/// "All fixed." from IT.
pub const FIXED: f64 = 32.0;
/// The same tiny word again.
pub const THANKS_AGAIN: f64 = 34.5;
/// And the same button.
pub const CLICK_AGAIN: f64 = 36.0;

/// Every sound effect, at the beat the picture shows it.
pub const CUES: &[(f64, Sfx)] = &[
    (DING, Sfx::Own(tune::ding)),
    (TYPE, Sfx::Own(tune::key)),
    (4.25, Sfx::Own(tune::key)),
    (4.50, Sfx::Own(tune::key)),
    (4.75, Sfx::Own(tune::key)),
    (5.00, Sfx::Own(tune::key)),
    (5.25, Sfx::Own(tune::key)),
    (5.50, Sfx::Own(tune::key)),
    (CLICK, Sfx::Own(tune::click)),
    (RACE, Sfx::Own(tune::swoosh)),
    (14.5, Sfx::Own(tune::ding)),
    (15.0, Sfx::Own(tune::ding)),
    (15.5, Sfx::Own(tune::ding)),
    (FIRST_REPLY, Sfx::Own(tune::flap)),
    (17.25, Sfx::Own(tune::swoosh)),
    (LETTERS, Sfx::Own(tune::flap)),
    (REMOVE, Sfx::Pop),
    (19.0, Sfx::Pop),
    (19.75, Sfx::Pop),
    (STAMP_1, Sfx::Own(tune::stamp)),
    (ESCAPE, Sfx::Float),
    (STOP, Sfx::Own(tune::slam)),
    (REPLYING, Sfx::Own(tune::stamp)),
    (ALL, Sfx::Own(tune::slam)),
    (STAMP_2, Sfx::Own(tune::stamp)),
    (WAVE, Sfx::Own(tune::surge)),
    (ME_TOO, Sfx::Own(tune::flap)),
    (ME_THREE, Sfx::Own(tune::flap)),
    (WIPEOUT, Sfx::Uhoh),
    (CRASH, Sfx::Own(tune::surge)),
    (FIXED, Sfx::Own(tune::ding)),
    (34.25, Sfx::Own(tune::stamp)),
    (THANKS_AGAIN, Sfx::Own(tune::key)),
    (34.75, Sfx::Own(tune::key)),
    (35.0, Sfx::Own(tune::key)),
    (CLICK_AGAIN, Sfx::Own(tune::click)),
    (36.5, Sfx::Own(tune::swoosh)),
];
