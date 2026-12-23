//! This film's own noises, made from sines and noise like the shared ones.
use sound::dsp::*;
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

pub fn drum(f: f32) -> Vec<f32> {
    add(sweep(0.3, move |t| f * (1.0 + 0.6 * (-t * 40.0).exp()), |t| env(t, 0.001, 0.09)), noise(0.03, f as u32, Biquad::bp(900.0, 1.0), |t| env(t, 0.0005, 0.006)))
}
/// A reedy brass note: stacked harmonics with a soft attack.
pub fn brass(midi: f32, sec: f32) -> Vec<f32> {
    let f = hz(midi);
    let shape = move |t: f32| (t / 0.012).min(1.0) * ((sec - t) / 0.05).clamp(0.0, 1.0) * (0.75 + 0.25 * (-t * 7.0).exp());
    let mut out = vec![];
    for h in 1..=6 {
        let k = h as f32;
        out = add(out, sweep(sec, move |t| f * k * (1.0 + 0.004 * (TAU * 5.5 * t).sin()), move |t| shape(t) / k * (1.0 - (-t * (60.0 / k)).exp())));
    }
    out
}
fn knock(f: f32) -> Vec<f32> {
    add(sweep(0.12, move |_| f, |t| env(t, 0.001, 0.022) * 0.7), noise(0.02, f as u32 * 3, Biquad::bp(f * 2.7, 2.0), |t| env(t, 0.0005, 0.004) * 1.5))
}
pub fn wood_low() -> Vec<f32> { knock(520.0) }
pub fn wood() -> Vec<f32> { knock(700.0) }
pub fn wood_high() -> Vec<f32> { knock(930.0) }
pub fn blink() -> Vec<f32> {
    add(sweep(0.08, |t| 1500.0 + 9000.0 * t, |t| env(t, 0.002, 0.02) * 0.6), {
        let mut late = vec![0.0; (0.13 * SR) as usize];
        late.extend(sweep(0.08, |t| 1900.0 + 9000.0 * t, |t| env(t, 0.002, 0.02) * 0.45));
        late
    })
}
fn wind(sec: f32, from: f32, to: f32, peak: f32) -> Vec<f32> {
    let mut rng = Rng(from as u32 * 13 + 1);
    let mut band = Biquad::bp(from, 0.9);
    let mut k = 0u32;
    gen(sec, |t| {
        k += 1;
        if k.is_multiple_of(96) {
            let mut next = Biquad::bp(from + (to - from) * t / sec, 0.9);
            next.keep(band);
            band = next;
        }
        let u = t / sec;
        band.p(rng.next()) * (t / 0.004).min(1.0) * (0.25 + (std::f32::consts::PI * u).sin()) * (1.0 - u) * peak
    })
}
pub fn whoosh() -> Vec<f32> { wind(0.42, 500.0, 4200.0, 3.6) }
pub fn whoosh_low() -> Vec<f32> { wind(0.6, 900.0, 160.0, 3.2) }
pub fn rise() -> Vec<f32> { add(wind(0.7, 300.0, 3000.0, 2.4), sweep(0.7, |t| 260.0 + 900.0 * t * t, |t| (t / 0.004).min(1.0) * (1.0 - t / 0.7) * 0.25)) }
/// A stomach that disagrees.
pub fn growl() -> Vec<f32> {
    sweep(0.8, |t| 78.0 + 34.0 * (TAU * 3.1 * t).sin() + 20.0 * (TAU * 11.0 * t).sin(), |t| (t / 0.01).min(1.0) * ((0.8 - t) / 0.25).clamp(0.0, 1.0) * (0.55 + 0.45 * (TAU * 23.0 * t).sin().abs()))
}
pub fn squeak() -> Vec<f32> { sweep(0.18, |t| 900.0 + 700.0 * (TAU * 4.0 * t).sin(), |t| env(t, 0.004, 0.06) * 0.5) }
fn scrape(f: f32) -> Vec<f32> { add(noise(0.4, f as u32, Biquad::bp(f, 1.6), |t| (t / 0.006).min(1.0) * ((0.4 - t) / 0.3).clamp(0.0, 1.0) * 1.5), drum(f / 9.0)) }
pub fn slide() -> Vec<f32> { scrape(1300.0) }
pub fn slide_back() -> Vec<f32> { scrape(1800.0) }
pub fn cricket() -> Vec<f32> {
    sweep(0.34, |_| 4300.0, |t| {
        let pulse = ((t * 28.0).fract() < 0.55) as u8 as f32;
        pulse * (t / 0.003).min(1.0) * ((0.34 - t) / 0.03).clamp(0.0, 1.0) * 0.16
    })
}
pub fn slam() -> Vec<f32> {
    add(sweep(0.4, |t| 52.0 + 210.0 * (-t * 30.0).exp(), |t| env(t, 0.001, 0.12) * 1.2), noise(0.14, 404, Biquad::bp(1900.0, 0.8), |t| env(t, 0.0005, 0.025) * 2.2))
}
/// Cheese under strain.
pub fn stretch() -> Vec<f32> {
    sweep(0.75, |t| 170.0 + 620.0 * t * t, |t| (t / 0.004).min(1.0) * (0.3 + 0.7 * (TAU * (18.0 + 30.0 * t) * t).sin().max(0.0)) * ((0.75 - t) / 0.06).clamp(0.0, 1.0) * 0.8)
}
pub fn snap() -> Vec<f32> {
    add(noise(0.07, 71, Biquad::hp(2500.0, 0.8), |t| env(t, 0.0003, 0.012) * 2.0), sweep(0.3, |t| 900.0 - 2000.0 * t, |t| env(t, 0.001, 0.07) * 0.7))
}
pub fn chomp() -> Vec<f32> {
    let jaw = sweep(0.3, |t| 60.0 + 260.0 * (-t * 45.0).exp(), |t| env(t, 0.001, 0.08) * 1.3);
    let teeth = noise(0.05, 33, Biquad::bp(2400.0, 1.4), |t| env(t, 0.0003, 0.008) * 3.0);
    add(jaw, add(teeth, drum(95.0)))
}
pub fn chew() -> Vec<f32> {
    let mut out = vec![];
    for i in 0..3 {
        let mut one = vec![0.0; (i as f32 * 0.21 * SR) as usize];
        one.extend(noise(0.12, 90 + i, Biquad::bp(700.0 + 90.0 * i as f32, 2.2), |t| env(t, 0.008, 0.03) * 2.4));
        out = add(out, one);
    }
    out
}
pub fn lick() -> Vec<f32> {
    add(wind(0.6, 2600.0, 500.0, 3.0), sweep(0.55, |t| 230.0 - 150.0 * t + 60.0 * (TAU * 13.0 * t).sin(), |t| env(t, 0.03, 0.18) * 0.6))
}
