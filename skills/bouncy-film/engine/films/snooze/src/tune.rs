//! The tune: D major, a plucked off-beat, a whistled hook, round bass and hand claps.
use crate::cues::{self, BEAT, END_BEAT};
use sound::dsp::*;
use sound::syn;

fn at(beat: f64) -> f64 { beat * BEAT }

/// Chord tones and bass root for each bar of four beats, repeating.
const BARS: [([f32; 3], f32); 4] = [([66.0, 69.0, 74.0], 38.0), ([66.0, 71.0, 74.0], 35.0), ([67.0, 71.0, 74.0], 43.0), ([64.0, 69.0, 73.0], 33.0)];
/// The whistled hook over two bars: (beat, note, length in beats).
const HOOK: [(f64, f32, f64); 11] = [
    (0.0, 81.0, 0.5), (0.5, 86.0, 0.5), (1.5, 83.0, 0.5), (2.0, 81.0, 1.0), (3.5, 78.0, 0.5),
    (4.0, 79.0, 0.5), (4.5, 83.0, 0.5), (5.5, 86.0, 0.5), (6.0, 85.0, 0.75), (7.0, 81.0, 0.25), (7.5, 83.0, 0.5),
];

pub fn music(len: usize) -> Stereo {
    let mut m = Stereo::new(len);
    let mut beat = 0.0;
    while beat < END_BEAT {
        let n = beat as usize;
        let (chord, root) = BARS[(n / 4) % 4];
        // readings leave room for the words: no whistle while a line is being said
        let busy = (cues::FAN + 1.0..cues::REWIND_A).contains(&beat) || (cues::HATER + 1.0..cues::PAUSE).contains(&beat) || (cues::COACH + 1.0..cues::OH_NO).contains(&beat);
        if beat >= cues::BIAS {
            if n.is_multiple_of(2) {
                m.add(&syn::kick(), at(beat), 0.75, 0.0);
                m.add(&syn::bass(root, 0.34), at(beat), 0.42, 0.0);
            } else {
                m.add(&syn::clap(n as u32 * 13 + 3), at(beat), 0.22, 0.12);
                m.add(&syn::bass(root + 7.0, 0.2), at(beat + 0.5), 0.3, 0.0);
            }
            m.add(&syn::shaker(n as u32 * 31 + 1), at(beat), 0.10, -0.35);
            // the second eighth a touch late: swing
            m.add(&syn::shaker(n as u32 * 47 + 9), at(beat + 0.54), 0.16, 0.35);
        }
        // strummed off-beat
        for (i, note) in chord.iter().enumerate() {
            let pan = -0.45 + 0.45 * i as f32;
            m.add(&syn::pluck(*note, 0.32, (n * 17 + i * 5 + 1) as u32), at(beat + 0.5) + i as f64 * 0.009, 0.20, pan);
        }
        let phase = beat % 8.0;
        for &(b, note, l) in HOOK.iter().filter(|h| h.0 >= phase && h.0 < phase + 1.0) {
            if !busy { m.add(&syn::whistle(note, (l * BEAT) as f32 * 0.92), at(beat - phase + b), 0.13, 0.08); }
        }
        beat += 1.0;
    }
    // the tape stops the band while it rewinds, and the best joke gets silence
    for r in [cues::REWIND_A, cues::REWIND_B] { m.mute(at(r), at(r + 0.75)); }
    m.mute(at(cues::PAUSE), at(cues::RING));
    m.mute(at(cues::OH_NO), at(cues::FINALE));
    m.mute(at(cues::SMACK_AGAIN), at(cues::AGAIN));
    // back loud on the punchlines
    for hit in [cues::RING, cues::AGAIN] {
        m.add(&syn::kick(), at(hit), 0.9, 0.0);
        m.add(&syn::clap(777), at(hit), 0.35, -0.2);
        for note in [62.0, 66.0, 69.0, 74.0] { m.add(&syn::pluck(note, 1.1, note as u32), at(hit), 0.28, 0.0); }
    }
    // a last chord to end on
    for (i, note) in [50.0, 62.0, 66.0, 69.0, 74.0, 78.0].iter().enumerate() {
        m.add(&syn::pluck(*note, 1.2, i as u32 + 40), at(cues::LAST_PERIOD) + i as f64 * 0.018, 0.22, 0.0);
    }
    m
}

/// The alarm clock itself rings until the ball shuts it up.
pub fn alarms(len: usize) -> Stereo {
    let mut s = Stereo::new(len);
    for (from, to, gain) in [(cues::HOOK, cues::SMACK, 0.20), (cues::FINALE, cues::SMACK_AGAIN, 0.17)] {
        s.add(&syn::alarm(((to - from) * BEAT) as f32), from * BEAT, gain, 0.0);
    }
    s
}
