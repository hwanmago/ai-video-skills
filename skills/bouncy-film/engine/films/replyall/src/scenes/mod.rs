//! The scene table. The beats live in `cues.rs`.
mod art;
mod click;
mod desk;
mod ending;
mod letters;
mod morning;
mod race;
mod wave;

use crate::cues;
pub use film::scene::{Entry, Scene};

pub fn table() -> Vec<Entry> {
    vec![
        Entry::new(cues::MORNING, cues::CLICKING, morning::Morning),
        Entry::new(cues::CLICKING, cues::RACE, click::Click),
        Entry::new(cues::RACE, cues::LETTERS, race::Race),
        Entry::new(cues::LETTERS, cues::WAVE, letters::Letters),
        Entry::new(cues::WAVE, cues::ENDING, wave::Wave),
        Entry::new(cues::ENDING, cues::END_BEAT, ending::Ending),
    ]
}
