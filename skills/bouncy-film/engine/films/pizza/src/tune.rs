//! The tune: D minor, tiptoeing pizzicato and hand drums while the narrator whispers,
//! true silence before the strike, then a full brass-and-clap chase, then tiptoes again.
use crate::cues::{self, BEAT, END_BEAT};
use sound::dsp::*;
use sound::syn;

pub mod fx;

fn at(beat: f64) -> f64 { beat * BEAT }

/// The sneaking line over four beats: (beat, note).
const SNEAK: [(f64, f32); 6] = [(0.0, 50.0), (0.75, 53.0), (1.0, 57.0), (2.0, 56.0), (2.5, 57.0), (3.5, 53.0)];
/// The chase melody over four beats.
const CHASE: [(f64, f32, f64); 7] = [(0.0, 74.0, 0.5), (0.5, 77.0, 0.5), (1.0, 81.0, 0.75), (2.0, 80.0, 0.5), (2.5, 81.0, 0.5), (3.0, 77.0, 0.5), (3.5, 74.0, 0.5)];

fn tiptoe(m: &mut Stereo, from: f64, to: f64, shift: f32) {
    let mut bar = from;
    while bar < to {
        for (i, &(b, note)) in SNEAK.iter().enumerate() {
            if bar + b >= to { break; }
            let pan = if i % 2 == 0 { -0.3 } else { 0.3 };
            m.add(&syn::pluck(note + shift, 0.34, (note as u32) * 7 + i as u32), at(bar + b), 0.30, pan);
            m.add(&syn::pluck(note + shift + 12.0, 0.18, i as u32 * 31 + 5), at(bar + b), 0.07, -pan);
        }
        for (b, g) in [(0.0, 0.34), (1.5, 0.16), (2.0, 0.26), (3.0, 0.12), (3.25, 0.16)] {
            if bar + b < to { m.add(&fx::drum(if g > 0.2 { 82.0 } else { 118.0 }), at(bar + b), g, 0.1); }
        }
        bar += 4.0;
    }
}

pub fn music(len: usize) -> Stereo {
    let mut m = Stereo::new(len);
    tiptoe(&mut m, cues::DUSK, cues::CAUGHT, 0.0);
    // the standoff climbs a step each time somebody insists
    tiptoe(&mut m, cues::STANDOFF, cues::PUSH_B - 2.0, 2.0);
    tiptoe(&mut m, cues::PUSH_B - 2.0, cues::LET_GO, 5.0);
    // the break: everything at once
    let mut beat = cues::STRIKE;
    while beat < cues::LICK {
        let n = (beat - cues::STRIKE) as usize;
        let root = [38.0, 38.0, 34.0, 33.0][(n / 2) % 4];
        m.add(&syn::kick(), at(beat), 0.85, 0.0);
        m.add(&syn::bass(root, 0.3), at(beat), 0.45, 0.0);
        m.add(&syn::bass(root + 12.0, 0.18), at(beat + 0.5), 0.3, 0.0);
        if n % 2 == 1 { m.add(&syn::clap(n as u32 * 11 + 1), at(beat), 0.34, 0.1); }
        m.add(&syn::shaker(n as u32 * 29 + 3), at(beat + 0.5), 0.2, 0.35);
        m.add(&fx::drum(150.0), at(beat + 0.75), 0.18, -0.3);
        for &(b, note, l) in CHASE.iter().filter(|h| h.0 >= (n % 4) as f64 && h.0 < (n % 4) as f64 + 1.0) {
            m.add(&fx::brass(note - 12.0, (l * BEAT) as f32 * 0.9), at(beat - (n % 4) as f64 + b), 0.2, -0.15);
            m.add(&fx::brass(note - 24.0, (l * BEAT) as f32 * 0.9), at(beat - (n % 4) as f64 + b), 0.14, 0.2);
        }
        beat += 1.0;
    }
    for note in [50.0, 57.0, 62.0, 65.0] { m.add(&fx::brass(note, 0.7), at(cues::STRIKE), 0.17, 0.0); }
    // the jaws close on a held breath
    m.mute(at(cues::CHOMP - 0.5), at(cues::CHOMP));
    tiptoe(&mut m, cues::END, END_BEAT - 1.0, 0.0);
    for (i, note) in [38.0, 50.0, 57.0, 65.0].iter().enumerate() {
        m.add(&syn::pluck(*note, 0.9, i as u32 + 90), at(END_BEAT - 1.0) + i as f64 * 0.04, 0.24, 0.0);
    }
    m.mute(at(cues::LET_GO + 0.5), at(cues::STRIKE));
    m
}

/// The room: a low hum of a party far off, gone for the silent pause.
pub fn room(len: usize) -> Stereo {
    let mut s = Stereo::new(len);
    let mut rng = Rng(77);
    let mut low = Biquad::bp(320.0, 0.7);
    for i in 0..len {
        let t = i as f32 / SR;
        let v = low.p(rng.next()) * (0.7 + 0.3 * (t * 2.3).sin() * (t * 0.7).cos());
        s.l[i] = v * 0.02;
        s.r[i] = v * 0.02;
    }
    s.mute(at(cues::PAUSE), at(cues::STRIKE));
    s
}
