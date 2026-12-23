//! What a scene is and how one takes over from the one before it.
use crate::engine::Ctx;
use skia_safe::{Canvas, Point};

/// How a scene takes over from the one before it. Each cut in a film should have its own
/// cause; a repeated transition reads as a slideshow.
#[derive(Clone, Copy)]
pub enum Enter {
    /// The scene itself handles the seam (something thrown or pulled across the lens).
    Cut,
    /// The camera whips up after something that leapt.
    Whip,
    /// A ring rolls in from a point and the new scene is what you see through it.
    Ring(Point),
    /// The old picture loses its footing and drops out of frame.
    Drop,
}

impl Enter {
    pub fn seconds(&self) -> f32 {
        match self {
            Enter::Cut => 0.0,
            Enter::Whip => 0.34,
            Enter::Ring(_) => 0.55,
            Enter::Drop => 0.45,
        }
    }
}

pub trait Scene {
    /// Paint the whole frame at film time `t` (seconds). Must depend on `t` only.
    fn draw(&self, c: &Canvas, t: f32, ctx: &Ctx);
    /// Fastest movement on screen in px per frame at `t`; it sets the motion blur.
    fn motion(&self, _t: f32) -> f32 { 0.0 }
    fn enter(&self) -> Enter { Enter::Cut }
}

/// One row of a film's scene table: the beats a scene owns.
pub struct Entry {
    pub start: f64,
    pub end: f64,
    pub scene: Box<dyn Scene>,
}

impl Entry {
    pub fn new(start: f64, end: f64, scene: impl Scene + 'static) -> Entry { Entry { start, end, scene: Box::new(scene) } }
}

/// Index of the scene that owns time `t`.
pub fn at(table: &[Entry], t: f32) -> usize {
    table.iter().position(|e| t < crate::time::b(e.end) - 1e-5).unwrap_or(table.len() - 1)
}
