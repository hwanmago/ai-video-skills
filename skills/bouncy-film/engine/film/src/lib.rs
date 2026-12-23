//! The shared picture engine: drawing, motion, glass, liquid, the renderer and the checks.
//! A film is a crate in `engine/films/` that fills in a [`Film`] and hands it to [`film!`].
pub mod ball;
pub mod camera;
pub mod checks;
pub mod cli;
pub mod ease;
pub mod engine;
pub mod fx;
pub mod glass;
pub mod goo;
pub mod scene;
pub mod soft;
pub mod spring;
pub mod text;
pub mod theme;
pub mod time;
pub mod words;

use sound::dsp::Stereo;
use sound::sfx::Sfx;
use std::sync::OnceLock;

/// Everything that makes one film different from another.
pub struct Film {
    /// frame in px, for example (1080, 1920) or (1920, 1080)
    pub size: (u32, u32),
    /// seconds a beat
    pub beat: f64,
    pub end_beat: f64,
    pub palette: theme::Palette,
    pub scenes: fn() -> Vec<scene::Entry>,
    /// every sound effect, at the beat the picture shows it
    pub cues: &'static [(f64, Sfx)],
    /// the tune, `len` samples long
    pub music: fn(usize) -> Stereo,
    /// sounds that come from things in the picture and last longer than a cue
    pub noises: fn(usize) -> Stereo,
}

static CURRENT: OnceLock<&'static Film> = OnceLock::new();

/// Select the film this process draws. The shared code reads size, tempo and colours from it.
pub fn install(film: &'static Film) {
    let first = CURRENT.get_or_init(|| film);
    assert!(std::ptr::eq(*first, film), "one film per process");
}
pub(crate) fn current() -> &'static Film { CURRENT.get().expect("no film installed") }

/// The whole `main.rs` of a film apart from its modules: the program and the shared checks.
#[macro_export]
macro_rules! film {
    ($film:expr) => {
        static FILM: $crate::Film = $film;

        fn main() { $crate::cli::main(&FILM) }

        #[cfg(test)]
        mod shared_checks {
            #[test]
            fn scenes_cover_the_whole_film_without_gap_or_overlap() { $crate::checks::scene_cover(&super::FILM) }
            #[test]
            fn no_scene_uses_one_spring_more_than_twice() { $crate::checks::spring_reuse(env!("CARGO_MANIFEST_DIR")) }
            #[test]
            fn a_range_writes_round_of_length_times_fps_frames() { $crate::checks::frame_count(&super::FILM) }
            #[test]
            fn a_frame_depends_only_on_its_time() { $crate::checks::frame_time(&super::FILM) }
            #[test]
            fn ball_lands_on_the_cue_beat() { $crate::checks::ball_on_beat(&super::FILM) }
            #[test]
            fn every_cue_sounds_on_its_beat() { $crate::checks::cue_on_beat(&super::FILM) }
            #[test]
            fn cues_are_in_time_order_and_inside_the_film() { $crate::checks::cue_order(&super::FILM) }
        }
    };
}
