//! Effects placed on the cue list, so sound and picture share the beat.
use crate::cues::{self, Sfx, BEAT};
use crate::dsp::*;
use crate::syn;

pub fn effects(len: usize, list: &[(f64, Sfx)]) -> Stereo {
    let mut s = Stereo::new(len);
    // pops climb the scale inside a sentence
    let scale = [74.0, 76.0, 78.0, 81.0, 83.0, 86.0];
    let mut run = 0;
    let mut last = -9.0;
    for (i, &(beat, kind)) in list.iter().enumerate() {
        let at = beat * BEAT;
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
        }
    }
    s
}

/// The alarm clock itself rings until the ball shuts it up.
pub fn alarms(len: usize) -> Stereo {
    let mut s = Stereo::new(len);
    for (from, to, gain) in [(cues::HOOK, cues::SMACK, 0.20), (cues::FINALE, cues::SMACK_AGAIN, 0.17)] {
        s.add(&syn::alarm(((to - from) * BEAT) as f32), from * BEAT, gain, 0.0);
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cues::{CUES, END_BEAT};
    /// Each effect starts within one picture frame (800 samples) of its cue's beat.
    #[test]
    fn every_cue_sounds_on_its_beat() {
        let len = idx(END_BEAT * BEAT);
        for &(beat, kind) in CUES {
            let one = effects(len, &[(beat, kind)]);
            let first = one.l.iter().zip(&one.r).position(|(l, r)| l.abs().max(r.abs()) > 0.004).expect("silent cue");
            let want = idx(beat * BEAT);
            assert!(first >= want && first - want <= 800, "{kind:?} at beat {beat}: {} samples late", first as i64 - want as i64);
        }
    }
    #[test]
    fn cues_are_in_time_order_and_inside_the_film() {
        assert!(CUES.windows(2).all(|w| w[0].0 <= w[1].0));
        assert!(CUES.iter().all(|c| c.0 >= 0.0 && c.0 < END_BEAT));
    }
}
