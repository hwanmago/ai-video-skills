//! 2D camera: position, zoom, roll, shake and a slow drift so that no hold is ever still.
//! `(x, y)` is the world point shown at the screen centre. `layer` gives depth: a far layer
//! follows the camera less than a near one.
#![allow(dead_code)]

use crate::time;
use skia_safe::Canvas;

#[derive(Clone, Copy)]
pub struct Camera {
    pub x: f32,
    pub y: f32,
    pub zoom: f32,
    pub rot: f32,
    pub shake: (f32, f32),
}

impl Default for Camera {
    fn default() -> Self { Camera { x: time::w() / 2.0, y: time::h() / 2.0, zoom: 1.0, rot: 0.0, shake: (0.0, 0.0) } }
}

impl Camera {
    pub fn at(x: f32, y: f32, zoom: f32) -> Self { Camera { x, y, zoom, ..Default::default() } }
    /// Slow hand-held float. Different `seed`s never move together.
    pub fn drift(mut self, t: f32, seed: f32, amount: f32) -> Self {
        self.x += (t * 1.31 + seed).sin() * 26.0 * amount;
        self.y += (t * 1.73 + seed * 2.0).cos() * 20.0 * amount;
        self.rot += (t * 1.07 + seed * 3.0).sin() * 0.9 * amount;
        self.zoom *= 1.0 + (t * 0.93 + seed).sin() * 0.018 * amount;
        self
    }
    /// Decaying shake after a hit at `t0`.
    pub fn shaken(mut self, t: f32, t0: f32, amp: f32) -> Self {
        let (x, y) = shake(t, t0, amp);
        self.shake = (self.shake.0 + x, self.shake.1 + y);
        self
    }
    /// `depth` 1 is the subject plane; below 1 is farther, above 1 nearer than the subject.
    pub fn layer(&self, c: &Canvas, depth: f32) {
        let z = 1.0 + (self.zoom - 1.0) * depth;
        let (mx, my) = (time::w() / 2.0, time::h() / 2.0);
        c.translate((mx + self.shake.0 * depth, my + self.shake.1 * depth));
        c.scale((z, z));
        c.rotate(self.rot * depth, None);
        c.translate((-(mx + (self.x - mx) * depth), -(my + (self.y - my) * depth)));
    }
    pub fn apply(&self, c: &Canvas) { self.layer(c, 1.0) }
}

pub fn shake(t: f32, t0: f32, amp: f32) -> (f32, f32) {
    let u = t - t0;
    if !(0.0..0.6).contains(&u) { return (0.0, 0.0); }
    let a = amp * (-u * 10.0).exp();
    (a * 0.5 * (u * 83.0).sin(), a * (u * 61.0).cos())
}
