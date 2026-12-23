//! Instruments and effects, made from sines and noise. No samples.
use crate::dsp::*;
use std::f32::consts::TAU;

fn gen(sec: f32, mut f: impl FnMut(f32) -> f32) -> Vec<f32> { (0..(sec * SR) as usize).map(|i| f(i as f32 / SR)).collect() }
fn env(t: f32, attack: f32, decay: f32) -> f32 { (t / attack).min(1.0) * (-(t - attack).max(0.0) / decay).exp() }
/// A sine whose pitch is a function of time.
fn sweep(sec: f32, freq: impl Fn(f32) -> f32, amp: impl Fn(f32) -> f32) -> Vec<f32> {
    let mut ph = 0.0f32;
    gen(sec, |t| {
        ph = (ph + freq(t) / SR).fract();
        (TAU * ph).sin() * amp(t)
    })
}
fn noise(sec: f32, seed: u32, mut filter: Biquad, amp: impl Fn(f32) -> f32) -> Vec<f32> {
    let mut rng = Rng(seed | 1);
    gen(sec, |t| filter.p(rng.next()) * amp(t))
}
fn add(mut a: Vec<f32>, b: Vec<f32>) -> Vec<f32> {
    if b.len() > a.len() { a.resize(b.len(), 0.0); }
    for (x, y) in a.iter_mut().zip(b) { *x += y; }
    a
}

pub fn kick() -> Vec<f32> { sweep(0.3, |t| 48.0 + 130.0 * (-t * 34.0).exp(), |t| env(t, 0.001, 0.11)) }
pub fn clap(seed: u32) -> Vec<f32> {
    noise(0.22, seed, Biquad::bp(1500.0, 0.9), |t| {
        let burst: f32 = [0.0, 0.011, 0.022].iter().map(|d| if t >= *d { (-(t - d) * 190.0).exp() } else { 0.0 }).sum();
        (burst + env(t, 0.001, 0.07) * 0.6) * 2.4
    })
}
pub fn shaker(seed: u32) -> Vec<f32> { noise(0.09, seed, Biquad::hp(6500.0, 0.8), |t| env(t, 0.012, 0.02)) }

/// A plucked string (Karplus-Strong): a burst of noise going round a damped delay.
pub fn pluck(midi: f32, sec: f32, seed: u32) -> Vec<f32> {
    let period = (SR / hz(midi)).round().max(2.0) as usize;
    let mut rng = Rng(seed | 1);
    let mut low = Biquad::lp(3800.0, 0.6);
    let mut line: Vec<f32> = (0..period).map(|_| low.p(rng.next())).collect();
    let mut k = 0;
    let mut prev = 0.0;
    gen(sec, |t| {
        let y = line[k];
        line[k] = (y + prev) * 0.5 * 0.996;
        prev = y;
        k = (k + 1) % period;
        y * (1.0 - (t / sec).powi(6))
    })
}
/// A whistled note with a little vibrato and breath.
pub fn whistle(midi: f32, sec: f32) -> Vec<f32> {
    let f = hz(midi);
    let shape = move |t: f32| (t / 0.025).min(1.0) * ((sec - t) / 0.06).clamp(0.0, 1.0);
    let tone = sweep(sec, |t| f * (1.0 - 0.05 * (-t * 40.0).exp()) * (1.0 + 0.008 * (TAU * 6.0 * t).sin() * (t / 0.2).min(1.0)), shape);
    add(tone, noise(sec, midi as u32 * 7, Biquad::bp(f, 9.0), move |t| shape(t) * 0.5))
}
pub fn bass(midi: f32, sec: f32) -> Vec<f32> {
    let f = hz(midi);
    let shape = move |t: f32| env(t, 0.004, sec * 0.7) * ((sec - t) / 0.02).clamp(0.0, 1.0);
    add(sweep(sec, |_| f, shape), sweep(sec, |_| f * 2.0, move |t| shape(t) * 0.3 * (-t * 12.0).exp()))
}
/// Twin bells: two close tones struck about sixteen times a second.
pub fn alarm(sec: f32) -> Vec<f32> {
    let strike = |t: f32| (-(t * 16.0).fract() * 3.0).exp() * ((sec - t) / 0.02).clamp(0.0, 1.0);
    let a = sweep(sec, |_| 2090.0, |t| strike(t) * 0.5);
    let b = sweep(sec, |_| 2620.0, |t| strike(t + 0.031) * 0.4);
    add(a, add(b, sweep(sec, |_| 3330.0, |t| strike(t) * 0.18)))
}

pub fn pop(midi: f32) -> Vec<f32> {
    let f = hz(midi);
    sweep(0.14, move |t| f * (0.62 + 0.38 * (t / 0.035).min(1.0)), |t| env(t, 0.002, 0.04))
}
/// The ball on something hard: a low body, a click and a boing.
pub fn smack() -> Vec<f32> {
    let body = sweep(0.35, |t| 70.0 + 190.0 * (-t * 28.0).exp(), |t| env(t, 0.001, 0.09));
    let click = noise(0.05, 91, Biquad::bp(2600.0, 1.2), |t| env(t, 0.0005, 0.008) * 2.0);
    let boing = sweep(0.4, |t| 310.0 * (1.0 + 0.22 * (TAU * 17.0 * t).sin() * (-t * 7.0).exp()), |t| env(t, 0.004, 0.11) * 0.35);
    add(body, add(click, boing))
}
pub fn plop() -> Vec<f32> {
    let drop = sweep(0.22, |t| 190.0 + 520.0 * (-t * 45.0).exp(), |t| env(t, 0.001, 0.06));
    add(drop, noise(0.03, 17, Biquad::bp(1800.0, 1.0), |t| env(t, 0.0005, 0.006) * 1.4))
}
/// Air rushing as a colour floods the screen.
pub fn flood() -> Vec<f32> {
    let mut rng = Rng(5150);
    let mut band = Biquad::bp(900.0, 0.8);
    let mut last = 0.0f32;
    gen(0.36, |t| {
        let f = 500.0 + 5200.0 * (t / 0.36);
        if t - last > 0.004 {
            last = t;
            let mut n = Biquad::bp(f, 0.9);
            std::mem::swap(&mut band, &mut n);
            band.keep(n);
        }
        band.p(rng.next()) * env(t, 0.006, 0.11) * 2.2
    })
}
pub fn float() -> Vec<f32> {
    sweep(0.9, |t| 420.0 + 620.0 * t + 26.0 * (TAU * 7.0 * t).sin(), |t| (t / 0.004).min(1.0) * ((0.9 - t) / 0.6).clamp(0.0, 1.0) * 0.6)
}
/// Tape spooling backwards: a chattering rising tone.
pub fn rewind() -> Vec<f32> {
    sweep(0.34, |t| 260.0 + 2600.0 * t + 380.0 * (TAU * 27.0 * t).sin(), |t| (t / 0.003).min(1.0) * ((0.34 - t) / 0.05).clamp(0.0, 1.0) * 0.5)
}
pub fn chime() -> Vec<f32> {
    let mut out = vec![];
    for (midi, gain) in [(86.0, 0.6), (90.0, 0.45), (93.0, 0.4), (98.0, 0.3)] {
        let f = hz(midi);
        out = add(out, sweep(1.6, move |_| f, move |t| env(t, 0.001, 0.45) * gain));
    }
    add(out, noise(0.04, 33, Biquad::hp(5000.0, 0.7), |t| env(t, 0.0005, 0.01)))
}
/// Rubber being pulled: a creak that climbs.
pub fn stretch() -> Vec<f32> {
    sweep(1.0, |t| 150.0 + 430.0 * t * t, |t| (t / 0.004).min(1.0) * (0.35 + 0.65 * (TAU * (14.0 + 26.0 * t) * t).sin().max(0.0)) * ((1.0 - t) / 0.12).clamp(0.0, 1.0) * 0.8)
}
/// Two falling notes: oh no.
pub fn uhoh() -> Vec<f32> {
    let note = |f: f32, at: f32| sweep(0.7, move |t| f * (1.0 - 0.07 * (t - at).max(0.0) / 0.25), move |t| if t < at { 0.0 } else { env(t - at, 0.008, 0.16) });
    add(note(392.0, 0.0), note(277.0, 0.22))
}
