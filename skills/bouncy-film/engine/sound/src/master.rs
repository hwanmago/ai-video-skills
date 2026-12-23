//! Loudness (BS.1770) and a look-ahead true peak limiter.
use crate::dsp::*;

pub fn lufs(s: &Stereo) -> f32 {
    let k = || (Biquad::raw(1.53512485958697, -2.69169618940638, 1.19839281085285, -1.69065929318241, 0.73248077421585), Biquad::raw(1.0, -2.0, 1.0, -1.99004745483398, 0.99007225036621));
    let mut sq = vec![0.0f64; s.l.len()];
    for ch in [&s.l, &s.r] {
        let (mut a, mut b) = k();
        for (out, x) in sq.iter_mut().zip(ch) { let y = b.p(a.p(*x)) as f64; *out += y * y; }
    }
    let (w, h) = (19200usize, 4800usize);
    let blocks: Vec<f64> = (0..).map(|i| i * h).take_while(|i| i + w <= sq.len()).map(|i| sq[i..i + w].iter().sum::<f64>() / w as f64).collect();
    let l = |z: f64| -0.691 + 10.0 * z.max(1e-20).log10();
    let gate = |v: &[f64], floor: f64| -> Vec<f64> { v.iter().copied().filter(|&z| l(z) > floor).collect() };
    let mean = |v: &[f64]| v.iter().sum::<f64>() / v.len().max(1) as f64;
    let loud = gate(&blocks, -70.0);
    let rel = gate(&loud, l(mean(&loud)) - 10.0);
    l(mean(&rel)) as f32
}

/// Peak between samples, by 8x windowed-sinc interpolation.
fn true_peaks(x: &[f32]) -> Vec<f32> {
    let mut tab = [[0.0f32; 24]; 8];
    for (p, row) in tab.iter_mut().enumerate() {
        for (k, c) in row.iter_mut().enumerate() {
            let d = k as f32 - 11.0 - p as f32 / 8.0;
            let sinc = if d.abs() < 1e-6 { 1.0 } else { (std::f32::consts::PI * d).sin() / (std::f32::consts::PI * d) };
            *c = sinc * (0.5 + 0.5 * (std::f32::consts::PI * d / 12.5).cos());
        }
    }
    (0..x.len())
        .map(|i| {
            let mut m = x[i].abs();
            if i >= 11 && i + 13 < x.len() && (x[i].abs() > 0.2 || x[i + 1].abs() > 0.2) {
                for row in &tab[1..] {
                    m = m.max(row.iter().zip(&x[i - 11..i + 13]).map(|(c, v)| c * v).sum::<f32>().abs());
                }
            }
            m
        })
        .collect()
}

/// Gain down ahead of each peak over `ceil` (linear), release over 60 ms.
pub fn limit(s: &mut Stereo, ceil: f32) {
    let (a, b) = (true_peaks(&s.l), true_peaks(&s.r));
    let n = s.l.len();
    let need: Vec<f32> = (0..n).map(|i| { let p = a[i].max(b[i]).max(if i > 0 { a[i - 1].max(b[i - 1]) } else { 0.0 }); if p > ceil { ceil / p } else { 1.0 } }).collect();
    let ahead = 144;
    let release = (-1.0f32 / (0.06 * SR)).exp();
    let mut env = 1.0f32;
    for i in 0..n {
        let want = need[i..(i + ahead).min(n)].iter().copied().fold(1.0f32, f32::min);
        env = if want < env { env + (want - env) * 0.06 } else { want + (env - want) * release };
        let g = env.min(need[i]);
        s.l[i] *= g;
        s.r[i] *= g;
    }
}
