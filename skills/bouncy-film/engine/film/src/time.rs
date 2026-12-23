//! Beat grid, frame size and small helpers. Times are film seconds everywhere. The tempo and
//! the frame come from the film being drawn.
use crate::current;

pub const FPS: f32 = 60.0;

/// Frame width in px.
pub fn w() -> f32 { current().size.0 as f32 }
/// Frame height in px.
pub fn h() -> f32 { current().size.1 as f32 }
/// Seconds a beat.
pub fn beat_len() -> f32 { current().beat as f32 }
/// Seconds at beat `n` (a cue constant or a plain number).
pub fn b(n: f64) -> f32 { (n * current().beat) as f32 }
pub fn beat(t: f32) -> f32 { t / beat_len() }
/// 1 on every beat, falling away before the next.
pub fn beat_pulse(t: f32) -> f32 { (-(t.max(0.0) % beat_len()) * 11.0).exp() }
pub fn end() -> f32 { b(current().end_beat) }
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
