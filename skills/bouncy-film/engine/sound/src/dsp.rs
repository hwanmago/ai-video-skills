//! Stereo buffer and the few filters the synth needs. 48 kHz throughout.
pub const SR: f32 = 48_000.0;

#[derive(Clone)]
pub struct Stereo { pub l: Vec<f32>, pub r: Vec<f32> }

impl Stereo {
    pub fn new(len: usize) -> Self { Stereo { l: vec![0.0; len], r: vec![0.0; len] } }
    /// Mix `x` in at `at` seconds with equal-power `pan` (-1 left .. 1 right).
    pub fn add(&mut self, x: &[f32], at: f64, gain: f32, pan: f32) {
        let a = ((pan + 1.0) * std::f32::consts::FRAC_PI_4).clamp(0.0, std::f32::consts::FRAC_PI_2);
        let (gl, gr) = (a.cos() * gain * 1.414, a.sin() * gain * 1.414);
        let start = idx(at);
        for (i, v) in x.iter().enumerate() {
            if start + i >= self.l.len() { break; }
            self.l[start + i] += v * gl;
            self.r[start + i] += v * gr;
        }
    }
    pub fn mix(&mut self, o: &Stereo, gain: f32) {
        for (a, b) in self.l.iter_mut().zip(&o.l) { *a += b * gain; }
        for (a, b) in self.r.iter_mut().zip(&o.r) { *a += b * gain; }
    }
    /// Silence from `a` to `b` seconds with 8 ms fades.
    pub fn mute(&mut self, a: f64, b: f64) {
        let (i, j) = (idx(a), idx(b).min(self.l.len()));
        let fade = 384.0;
        for k in i.saturating_sub(384)..(j + 384).min(self.l.len()) {
            let g = if k < i { (i - k) as f32 / fade } else if k >= j { (k - j) as f32 / fade } else { 0.0 };
            self.l[k] *= g.min(1.0);
            self.r[k] *= g.min(1.0);
        }
    }
}
pub fn idx(t: f64) -> usize { (t * SR as f64).round().max(0.0) as usize }
pub fn hz(midi: f32) -> f32 { 440.0 * 2f32.powf((midi - 69.0) / 12.0) }
pub fn db(x: f32) -> f32 { 10f32.powf(x / 20.0) }

#[derive(Clone, Copy)]
pub struct Biquad { b0: f32, b1: f32, b2: f32, a1: f32, a2: f32, z1: f32, z2: f32 }
impl Biquad {
    pub fn raw(b0: f64, b1: f64, b2: f64, a1: f64, a2: f64) -> Self {
        Biquad { b0: b0 as f32, b1: b1 as f32, b2: b2 as f32, a1: a1 as f32, a2: a2 as f32, z1: 0.0, z2: 0.0 }
    }
    fn design(f: f32, q: f32, pick: impl Fn(f32, f32) -> (f32, f32, f32)) -> Self {
        let w = std::f32::consts::TAU * (f / SR).min(0.45);
        let (alpha, cos) = (w.sin() / (2.0 * q), w.cos());
        let (b0, b1, b2) = pick(cos, alpha);
        let a0 = 1.0 + alpha;
        Biquad { b0: b0 / a0, b1: b1 / a0, b2: b2 / a0, a1: -2.0 * cos / a0, a2: (1.0 - alpha) / a0, z1: 0.0, z2: 0.0 }
    }
    pub fn lp(f: f32, q: f32) -> Self { Self::design(f, q, |c, _| ((1.0 - c) / 2.0, 1.0 - c, (1.0 - c) / 2.0)) }
    pub fn hp(f: f32, q: f32) -> Self { Self::design(f, q, |c, _| ((1.0 + c) / 2.0, -(1.0 + c), (1.0 + c) / 2.0)) }
    pub fn bp(f: f32, q: f32) -> Self { Self::design(f, q, |_, a| (a, 0.0, -a)) }
    /// Carry the filter memory over after a retune, so a sweep does not click.
    pub fn keep(&mut self, old: Biquad) { self.z1 = old.z1; self.z2 = old.z2; }
    pub fn p(&mut self, x: f32) -> f32 {
        let y = self.b0 * x + self.z1;
        self.z1 = self.b1 * x - self.a1 * y + self.z2;
        self.z2 = self.b2 * x - self.a2 * y;
        y
    }
}

/// Seeded noise, so two runs give the same file.
pub struct Rng(pub u32);
impl Rng {
    #[allow(clippy::should_implement_trait)]
    pub fn next(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 as f32 / u32::MAX as f32) * 2.0 - 1.0
    }
}
