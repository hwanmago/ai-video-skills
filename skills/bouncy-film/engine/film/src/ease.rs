//! Easing curves on 0..1. Nothing on screen moves linearly: pick by what the thing is.
#![allow(dead_code)] // a toolbox for new films, not only the demo

use crate::time::clamp01;

pub fn smooth(u: f32) -> f32 { let u = clamp01(u); u * u * (3.0 - 2.0 * u) }
pub fn smoother(u: f32) -> f32 { let u = clamp01(u); u * u * u * (u * (u * 6.0 - 15.0) + 10.0) }
pub fn in_quad(u: f32) -> f32 { let u = clamp01(u); u * u }
pub fn in_cubic(u: f32) -> f32 { let u = clamp01(u); u * u * u }
pub fn out_quad(u: f32) -> f32 { let u = 1.0 - clamp01(u); 1.0 - u * u }
pub fn out_cubic(u: f32) -> f32 { let u = 1.0 - clamp01(u); 1.0 - u * u * u }
pub fn out_expo(u: f32) -> f32 { let u = clamp01(u); if u >= 1.0 { 1.0 } else { 1.0 - 2f32.powf(-10.0 * u) } }
/// Strong in-out for whips.
pub fn in_out_quint(u: f32) -> f32 {
    let u = clamp01(u);
    if u < 0.5 { 16.0 * u.powi(5) } else { 1.0 - (-2.0 * u + 2.0).powi(5) / 2.0 }
}
pub fn in_out_quart(u: f32) -> f32 {
    let u = clamp01(u);
    if u < 0.5 { 8.0 * u.powi(4) } else { 1.0 - (-2.0 * u + 2.0).powi(4) / 2.0 }
}
/// Goes past the target by about `s / 10` and comes back.
pub fn out_back(u: f32, s: f32) -> f32 { let u = clamp01(u) - 1.0; 1.0 + (s + 1.0) * u * u * u + s * u * u }
/// Pulls back by about `s / 10` before leaving. Exits and wind-ups.
pub fn in_back(u: f32, s: f32) -> f32 { let u = clamp01(u); (s + 1.0) * u * u * u - s * u * u }
