//! Beat grid and small helpers. Times are film seconds everywhere.
use crate::cues::{BEAT, END_BEAT};

pub const B: f32 = BEAT as f32;
pub const FPS: f32 = 60.0;
pub const W: f32 = 1080.0;
pub const H: f32 = 1920.0;

/// Seconds at beat `n` (a cue constant or a plain number).
pub fn b(n: f64) -> f32 { (n * BEAT) as f32 }
pub fn beat(t: f32) -> f32 { t / B }
/// 1 on every beat, falling away before the next.
pub fn beat_pulse(t: f32) -> f32 { (-(t.max(0.0) % B) * 11.0).exp() }
pub fn end() -> f32 { b(END_BEAT) }
pub fn clamp01(x: f32) -> f32 { x.clamp(0.0, 1.0) }
/// 0 before t0, 1 after t1, linear between. Ease the result yourself.
pub fn seg(t: f32, t0: f32, t1: f32) -> f32 { clamp01((t - t0) / (t1 - t0)) }
/// Cheap deterministic noise in 0..1.
pub fn hash(n: f32) -> f32 {
    let mut x = n.to_bits().wrapping_mul(0x9E3779B1);
    x ^= x >> 15;
    x = x.wrapping_mul(0x85EBCA6B);
    x ^= x >> 13;
    (x & 0xFFFFFF) as f32 / 16777215.0
}
