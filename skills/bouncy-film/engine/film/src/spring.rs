//! Closed-form damped springs: the value at any time, with no simulation state, so a
//! frame can be rendered alone and in any order. Give each thing its own weight.
#![allow(dead_code)] // a toolbox for new films, not only the demo

#[derive(Clone, Copy)]
pub struct Spring {
    /// damping ratio: under 1 overshoots, which is the bounce
    pub zeta: f32,
    pub omega: f32,
}

impl Spring {
    /// A spring that stays within 1 % of its target after `seconds` (from rest).
    pub fn settle(zeta: f32, seconds: f32) -> Self {
        let zeta = zeta.clamp(0.1, 0.99);
        // the envelope is exp(-zeta*omega*t) / sqrt(1 - zeta^2)
        let k = -(0.01f32 * (1.0 - zeta * zeta).sqrt()).ln();
        Spring { zeta, omega: k / (zeta * seconds) }
    }
    /// Position at `t` for something that starts at `from` with velocity `v0` and is pulled
    /// to `to`. Use `v0` to hand a moving thing over to the spring without a stop.
    pub fn eval(&self, t: f32, from: f32, v0: f32, to: f32) -> f32 {
        if t <= 0.0 { return from; }
        let (z, w) = (self.zeta, self.omega);
        let wd = w * (1.0 - z * z).sqrt();
        let x0 = from - to;
        to + (-z * w * t).exp() * (x0 * (wd * t).cos() + (v0 + z * w * x0) / wd * (wd * t).sin())
    }
    /// Step response 0 -> 1. Exactly 0 at and before t = 0.
    pub fn step(&self, t: f32) -> f32 { self.eval(t, 0.0, 0.0, 1.0) }
    /// Step with a wind-up: dips to `-back` in the 0.1 s before `t = 0`, then goes.
    pub fn act(&self, t: f32, back: f32) -> f32 {
        if t <= 0.0 { return -back * crate::ease::smooth((t + 0.1) / 0.1); }
        self.eval(t, -back, 0.0, 1.0)
    }
}

/// Impact envelope: 1 at t = 0, then a damped cosine. Use it to squash on contact.
pub fn hit(t: f32, hz: f32, decay: f32) -> f32 {
    if t < 0.0 { 0.0 } else { (-decay * t).exp() * (std::f32::consts::TAU * hz * t).cos() }
}
/// Damped sine kick: 0 at t = 0, rings and dies.
pub fn kick(t: f32, hz: f32, decay: f32) -> f32 {
    if t <= 0.0 { 0.0 } else { (-decay * t).exp() * (std::f32::consts::TAU * hz * t).sin() }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn step_is_zero_before_start_and_settled_after_its_time() {
        for zeta in [0.2, 0.35, 0.48, 0.7, 0.9] {
            for secs in [0.1, 0.45, 1.3] {
                let s = Spring::settle(zeta, secs);
                for t in [-1.0, -0.001, 0.0] { assert_eq!(s.step(t), 0.0); }
                for i in 0..2000 {
                    let t = secs + i as f32 * 0.002;
                    assert!((s.step(t) - 1.0).abs() <= 0.01, "zeta {zeta} secs {secs} t {t}");
                }
            }
        }
    }
}
