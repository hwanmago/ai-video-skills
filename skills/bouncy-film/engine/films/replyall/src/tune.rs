//! A tiny polite office bossa that gains an instrument with every reply until it is a marching
//! band, and the noises of a great deal of paper. All made from sines and noise.
use crate::cues::{self, BEAT, END_BEAT};
use sound::dsp::*;
use sound::syn;
use std::f32::consts::TAU;

fn at(beat: f64) -> f64 { beat * BEAT }

fn gen(sec: f32, mut f: impl FnMut(f32) -> f32) -> Vec<f32> { (0..(sec * SR) as usize).map(|i| f(i as f32 / SR)).collect() }
fn env(t: f32, attack: f32, decay: f32) -> f32 { (t / attack).min(1.0) * (-(t - attack).max(0.0) / decay).exp() }
fn noise(sec: f32, seed: u32, mut filter: Biquad, amp: impl Fn(f32) -> f32) -> Vec<f32> {
    let mut rng = Rng(seed | 1);
    gen(sec, |t| filter.p(rng.next()) * amp(t))
}
fn sum(mut a: Vec<f32>, b: Vec<f32>) -> Vec<f32> {
    if b.len() > a.len() { a.resize(b.len(), 0.0); }
    for (x, y) in a.iter_mut().zip(b) { *x += y; }
    a
}
fn tone(sec: f32, freq: impl Fn(f32) -> f32, amp: impl Fn(f32) -> f32) -> Vec<f32> {
    let mut ph = 0.0f32;
    gen(sec, |t| {
        ph = (ph + freq(t) / SR).fract();
        (TAU * ph).sin() * amp(t)
    })
}

// ---- effects ----
/// The polite mail bell.
pub fn ding() -> Vec<f32> {
    let bell = |f: f32, late: f32, g: f32| tone(0.7, move |_| f, move |t| if t < late { 0.0 } else { env(t - late, 0.002, 0.16) * g });
    sum(bell(1318.5, 0.0, 0.8), bell(1760.0, 0.09, 0.6))
}
/// One key going down.
pub fn key() -> Vec<f32> { sum(noise(0.04, 71, Biquad::bp(3400.0, 1.4), |t| env(t, 0.0005, 0.006) * 2.6), tone(0.05, |_| 240.0, |t| env(t, 0.001, 0.012) * 0.6)) }
/// The mouse button: down, and a little later up.
pub fn click() -> Vec<f32> {
    let tick = |late: f32, g: f32| noise(0.16, 137, Biquad::bp(2300.0, 2.0), move |t| if t < late { 0.0 } else { env(t - late, 0.0004, 0.008) * g });
    sum(sum(tick(0.0, 5.0), tick(0.11, 2.6)), tone(0.2, |t| 90.0 + 130.0 * (-t * 50.0).exp(), |t| env(t, 0.001, 0.05) * 1.1))
}
pub fn swoosh() -> Vec<f32> {
    let mut rng = Rng(909);
    let mut band = Biquad::bp(500.0, 1.1);
    let mut n = 0u32;
    gen(0.55, |t| {
        if n.is_multiple_of(192) {
            let mut next = Biquad::bp(500.0 + 3600.0 * (t / 0.55), 1.1);
            next.keep(band);
            band = next;
        }
        n += 1;
        band.p(rng.next()) * (t / 0.02).min(1.0) * (std::f32::consts::PI * (t / 0.55)).sin().max(0.18) * ((0.55 - t) / 0.1).clamp(0.0, 1.0) * 2.0
    })
}
/// An envelope flapping past: a few quick slaps of paper.
pub fn flap() -> Vec<f32> { noise(0.3, 313, Biquad::bp(2000.0, 0.8), |t| (1.0 - (t / 0.065).fract()).powi(5) * (-t * 7.0).exp() * 2.6) }
/// A rubber stamp.
pub fn stamp() -> Vec<f32> { sum(tone(0.22, |t| 80.0 + 160.0 * (-t * 40.0).exp(), |t| env(t, 0.001, 0.06)), noise(0.07, 41, Biquad::bp(1100.0, 0.9), |t| env(t, 0.0005, 0.016) * 2.0)) }
/// A slab of bad temper hitting the desk.
pub fn slam() -> Vec<f32> {
    let body = tone(0.6, |t| 44.0 + 120.0 * (-t * 22.0).exp(), |t| env(t, 0.001, 0.17) * 1.4);
    let crack = noise(0.25, 87, Biquad::lp(2400.0, 0.7), |t| env(t, 0.0005, 0.04) * 1.6);
    sum(body, crack)
}
/// Water made of paper.
pub fn surge() -> Vec<f32> { noise(1.3, 1201, Biquad::lp(1700.0, 0.8), |t| (t / 0.015).min(1.0) * (0.3 + 0.7 * (std::f32::consts::PI * t / 1.3).sin()) * (0.7 + 0.3 * (t * 38.0).sin()) * ((1.3 - t) / 0.3).clamp(0.0, 1.0) * 1.5) }

// ---- the band ----
fn rim(seed: u32) -> Vec<f32> { sum(noise(0.05, seed, Biquad::bp(1900.0, 3.0), |t| env(t, 0.0004, 0.008) * 3.0), tone(0.05, |_| 820.0, |t| env(t, 0.0005, 0.01) * 0.5)) }
fn snare(seed: u32, len: f32) -> Vec<f32> { sum(noise(len * 3.0, seed, Biquad::bp(2600.0, 0.6), move |t| env(t, 0.001, len * 0.6) * 1.7), tone(0.1, |_| 186.0, |t| env(t, 0.001, 0.03) * 0.6)) }
fn cymbal(seed: u32) -> Vec<f32> { noise(1.1, seed, Biquad::hp(4800.0, 0.8), |t| env(t, 0.002, 0.3)) }
/// Brass from a stack of harmonics that opens as the note speaks.
fn brass(midi: f32, sec: f32) -> Vec<f32> {
    let f = hz(midi);
    let mut ph = 0.0f32;
    gen(sec, |t| {
        ph = (ph + f * (1.0 + 0.006 * (TAU * 5.5 * t).sin()) / SR).fract();
        let open = 2.0 + 5.0 * env(t, 0.03, 0.25);
        let mut v = 0.0;
        for h in 1..=8 {
            v += (TAU * ph * h as f32).sin() / h as f32 * (open - h as f32 + 1.0).clamp(0.0, 1.0);
        }
        v * (t / 0.02).min(1.0) * ((sec - t) / 0.05).clamp(0.0, 1.0) * 0.6
    })
}
fn tuba(midi: f32, sec: f32) -> Vec<f32> {
    let f = hz(midi);
    let shape = move |t: f32| (t / 0.012).min(1.0) * ((sec - t) / 0.08).clamp(0.0, 1.0);
    sum(sum(tone(sec, move |_| f, shape), tone(sec, move |_| f * 2.0, move |t| shape(t) * 0.45)), tone(sec, move |_| f * 3.0, move |t| shape(t) * 0.18))
}
fn glock(midi: f32) -> Vec<f32> {
    let f = hz(midi);
    sum(tone(0.5, move |_| f, |t| env(t, 0.001, 0.14)), tone(0.3, move |_| f * 2.76, |t| env(t, 0.001, 0.05) * 0.4))
}

/// Chords and bass roots, two beats each: F, Gm7, C7, F.
const BARS: [([f32; 4], f32); 4] = [([57.0, 60.0, 64.0, 69.0], 41.0), ([58.0, 62.0, 65.0, 67.0], 43.0), ([58.0, 60.0, 64.0, 67.0], 36.0), ([57.0, 60.0, 65.0, 69.0], 41.0)];
/// The hummed tune over eight beats: (beat, note, length in beats).
const TUNE: [(f64, f32, f64); 10] = [(0.0, 81.0, 0.75), (0.75, 79.0, 0.25), (1.0, 77.0, 1.0), (2.5, 79.0, 0.5), (3.0, 81.0, 0.75), (4.0, 82.0, 0.75), (5.0, 84.0, 0.5), (5.5, 82.0, 0.5), (6.0, 81.0, 1.0), (7.5, 79.0, 0.5)];

pub fn music(len: usize) -> Stereo {
    let mut m = Stereo::new(len);
    let mut step = 0u32;
    // half-beat grid
    while (step as f64) * 0.5 < END_BEAT {
        let beat = step as f64 * 0.5;
        step += 1;
        let ending = beat >= cues::ENDING;
        let phase = (beat % 8.0 * 2.0) as u32;
        let (chord, root) = BARS[(beat / 2.0) as usize % 4];
        let march = beat >= cues::WAVE && !ending;
        // the guitar: the bossa's own syncopation, there from the first second
        if [0, 3, 4, 7, 10, 12, 13].contains(&phase) {
            for (i, note) in chord.iter().enumerate() {
                let gain = if ending { 0.17 } else { 0.21 };
                m.add(&syn::pluck(*note, 0.3, step * 13 + i as u32 * 5 + 1), at(beat) + i as f64 * 0.012, gain, -0.35 + 0.1 * i as f32);
            }
        }
        // the first mail: a shaker
        if beat >= cues::DING && !ending { m.add(&syn::shaker(step * 31 + 1), at(beat), if step.is_multiple_of(2) { 0.16 } else { 0.11 }, 0.4); }
        // the first "Thanks!": a bass
        if beat >= cues::TYPE && !ending {
            match phase % 8 {
                0 => m.add(&syn::bass(root, 0.6), at(beat), 0.5, 0.0),
                3 | 4 => m.add(&syn::bass(root + 7.0, 0.3), at(beat), 0.34, 0.0),
                7 => m.add(&syn::bass(root, 0.2), at(beat), 0.3, 0.0),
                _ => {}
            }
        }
        // 412 inboxes: the rim clicks its clave
        if beat >= cues::RACE && !ending && [0, 3, 6, 10, 13].contains(&phase) { m.add(&rim(step * 7 + 3), at(beat), 0.34, -0.45); }
        // "Please remove me": a soft kick, and someone hums along
        if beat >= cues::LETTERS && !ending && beat.fract() == 0.0 && (beat as u32).is_multiple_of(2) { m.add(&syn::kick(), at(beat), if march { 0.95 } else { 0.55 }, 0.0); }
        // "STOP": a tuba goes oom-pah, hands join
        if beat >= cues::STOP && !ending {
            let pah = step.is_multiple_of(2);
            m.add(&tuba(root - if pah { 5.0 } else { 0.0 }, 0.2), at(beat), if pah { 0.2 } else { 0.3 }, 0.12);
            if beat.fract() == 0.0 && (beat as u32) % 2 == 1 { m.add(&syn::clap(step * 19 + 7), at(beat), 0.3, 0.2); }
        }
        // the wave: the whole marching band
        if march {
            m.add(&snare(step * 23 + 5, 0.05), at(beat), if phase.is_multiple_of(4) { 0.34 } else { 0.18 }, -0.2);
            m.add(&snare(step * 29 + 11, 0.03), at(beat + 0.25), 0.11, -0.2);
            if phase.is_multiple_of(8) { m.add(&cymbal(step * 3 + 1), at(beat), 0.24, 0.3); }
            m.add(&glock(chord[(step % 4) as usize] + 24.0), at(beat), 0.09, 0.5);
        }
    }
    // the tune: whistled politely from the first "Thanks!", blown on brass by the end
    let mut bar = 0.0;
    while bar < cues::ENDING {
        for &(beat, note, long) in &TUNE {
            let beat = bar + beat;
            if beat >= cues::ENDING { continue; }
            let sec = (long * BEAT) as f32 * 0.92;
            if beat >= cues::WAVE {
                m.add(&brass(note - 12.0, sec), at(beat), 0.27, -0.15);
                m.add(&brass(note - 17.0, sec), at(beat), 0.17, 0.25);
            } else if beat >= cues::STOP {
                m.add(&brass(note - 12.0, sec), at(beat), 0.14, -0.1);
            } else if (cues::TYPE..cues::REMOVE).contains(&beat) {
                m.add(&syn::whistle(note, sec), at(beat), 0.09, 0.15);
            }
        }
        bar += 8.0;
    }
    // the click stops the world, until the mail leaves
    m.mute(at(cues::PAUSE), at(cues::RACE));
    // the wave breaks and the band is gone
    m.mute(at(cues::ENDING), at(cues::ENDING + 0.75));
    // the second click: silence, then they are all back at once
    m.mute(at(cues::CLICK_AGAIN), at(cues::CLICK_AGAIN + 1.0));
    let back = cues::CLICK_AGAIN + 1.0;
    let mut k = 0;
    while back + k as f64 * 0.125 < END_BEAT {
        let beat = back + k as f64 * 0.125;
        m.add(&snare(k * 37 + 9, 0.03), at(beat), 0.08 + 0.014 * k as f32, -0.2);
        if k.is_multiple_of(4) { m.add(&tuba(if k.is_multiple_of(8) { 41.0 } else { 36.0 }, 0.2), at(beat), 0.34, 0.1); }
        k += 1;
    }
    m.add(&cymbal(99), at(back), 0.3, 0.3);
    m.add(&syn::kick(), at(back), 0.9, 0.0);
    for note in [65.0, 69.0, 72.0] { m.add(&brass(note, 0.45), at(back), 0.17, 0.0); }
    m
}

/// Paper: a rustle that thickens as the heap grows, then settles round the buried desk.
pub fn paper(len: usize) -> Stereo {
    let mut s = Stereo::new(len);
    let (from, to) = (cues::RACE + 0.5, cues::ENDING);
    let mut rng = Rng(4242);
    let mut beat = from;
    while beat < to {
        let k = ((beat - from) / (to - from)) as f32;
        let seed = (beat * 997.0) as u32;
        let slap = noise(0.06, seed, Biquad::bp(1600.0 + 1400.0 * rng.next().abs(), 0.9), |t| env(t, 0.001, 0.012));
        s.add(&slap, at(beat), 0.14 + 0.22 * k, rng.next() * 0.8);
        beat += (0.5 - 0.42 * k as f64) * (0.6 + 0.6 * rng.next().abs() as f64);
    }
    // the lamp and the cup feel each slam
    for (hit, f) in [(cues::STOP + 0.3, 2350.0), (cues::ALL, 2350.0), (cues::CLICK, 1900.0)] {
        s.add(&tone(0.4, move |_| f, |t| env(t, 0.001, 0.08)), at(hit), 0.07, 0.55);
    }
    s
}
