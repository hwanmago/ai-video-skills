//! Effects placed on the cue list, so sound and picture share the beat.
use crate::dsp::*;
use crate::syn;

/// What a cue sounds like.
#[derive(Clone, Copy, Debug)]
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
    /// a film's own effect, made in its `tune.rs`
    Own(fn() -> Vec<f32>),
}

pub fn effects(len: usize, list: &[(f64, Sfx)], beat_len: f64) -> Stereo {
    let mut s = Stereo::new(len);
    // pops climb the scale inside a sentence
    let scale = [74.0, 76.0, 78.0, 81.0, 83.0, 86.0];
    let mut run = 0;
    let mut last = -9.0;
    for (i, &(beat, kind)) in list.iter().enumerate() {
        let at = beat * beat_len;
        let pan = [-0.25, 0.2, -0.1, 0.3][i % 4];
        match kind {
            Sfx::Pop => {
                run = if beat - last <= 1.0 { run + 1 } else { 0 };
                last = beat;
                s.add(&syn::pop(scale[run % scale.len()]), at, 0.42, pan);
            }
            Sfx::Smack => s.add(&syn::smack(), at, 0.95, 0.0),
            Sfx::Plop => s.add(&syn::plop(), at, 0.7, 0.3),
            Sfx::Flood => s.add(&syn::flood(), at, 0.45, -pan),
            Sfx::Float => s.add(&syn::float(), at, 0.3, -0.2),
            Sfx::Rewind => s.add(&syn::rewind(), at, 0.45, 0.0),
            Sfx::Chime => s.add(&syn::chime(), at, 0.5, -0.1),
            Sfx::Stretch => s.add(&syn::stretch(), at, 0.45, 0.1),
            Sfx::Uhoh => s.add(&syn::uhoh(), at, 0.6, 0.0),
            Sfx::Own(make) => s.add(&make(), at, 0.5, pan),
        }
    }
    s
}
