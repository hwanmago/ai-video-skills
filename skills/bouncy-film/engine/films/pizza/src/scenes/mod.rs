//! The scene table. Every seam is drawn by the scenes themselves, each with its own cause.
mod approach;
mod art;
mod chase;
mod dog;
mod dusk;
mod ending;
mod hand;
mod kit;
mod slice;
mod standoff;
mod still;

use crate::cues;
pub use film::scene::{Entry, Scene};

pub fn table() -> Vec<Entry> {
    vec![
        Entry::new(cues::DUSK, cues::APPROACH, dusk::Dusk),
        Entry::new(cues::APPROACH, cues::STANDOFF, approach::Approach),
        Entry::new(cues::STANDOFF, cues::PAUSE, standoff::Standoff),
        Entry::new(cues::PAUSE, cues::TUG, still::Still),
        Entry::new(cues::TUG, cues::DOG, chase::Tug),
        Entry::new(cues::DOG, cues::END, dog::DogShot),
        Entry::new(cues::END, cues::END_BEAT, ending::Ending),
    ]
}
