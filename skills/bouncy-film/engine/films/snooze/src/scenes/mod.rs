//! The scene table: which scene owns which beats. To change the story, edit a scene
//! file and this table; the beats themselves live in `cues.rs`.
mod bias;
mod coach;
mod fan;
mod finale;
mod hater;
mod hook;
mod kit;
mod art;

use crate::cues;
pub use film::scene::{Enter, Entry, Scene};

pub fn table() -> Vec<Entry> {
    vec![
        Entry::new(cues::HOOK, cues::BIAS, hook::Hook),
        Entry::new(cues::BIAS, cues::FAN, bias::Bias),
        Entry::new(cues::FAN, cues::HATER, fan::Fan),
        Entry::new(cues::HATER, cues::COACH, hater::Hater),
        Entry::new(cues::COACH, cues::FINALE, coach::Coach),
        Entry::new(cues::FINALE, cues::END_BEAT, finale::Finale),
    ]
}
