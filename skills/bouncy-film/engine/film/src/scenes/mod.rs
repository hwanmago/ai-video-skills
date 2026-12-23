//! The scene table: which scene owns which beats. To change the story, edit a scene
//! file and this table; the beats themselves live in `engine/cues.rs`.
mod bias;
mod coach;
mod fan;
mod finale;
mod hater;
mod hook;
mod kit;
mod art;

use crate::cues;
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
    /// Paint the whole 1080x1920 frame at film time `t` (seconds). Must depend on `t` only.
    fn draw(&self, c: &Canvas, t: f32, ctx: &Ctx);
    /// Fastest movement on screen in px per frame at `t`; it sets the motion blur.
    fn motion(&self, _t: f32) -> f32 { 0.0 }
    fn enter(&self) -> Enter { Enter::Cut }
}

pub struct Entry {
    pub start: f64,
    pub end: f64,
    pub scene: Box<dyn Scene>,
}

pub fn table() -> Vec<Entry> {
    fn e(start: f64, end: f64, scene: impl Scene + 'static) -> Entry { Entry { start, end, scene: Box::new(scene) } }
    vec![
        e(cues::HOOK, cues::BIAS, hook::Hook),
        e(cues::BIAS, cues::FAN, bias::Bias),
        e(cues::FAN, cues::HATER, fan::Fan),
        e(cues::HATER, cues::COACH, hater::Hater),
        e(cues::COACH, cues::FINALE, coach::Coach),
        e(cues::FINALE, cues::END_BEAT, finale::Finale),
    ]
}

/// Index of the scene that owns time `t`.
pub fn at(table: &[Entry], t: f32) -> usize {
    table.iter().position(|e| t < crate::time::b(e.end) - 1e-5).unwrap_or(table.len() - 1)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn scenes_cover_the_whole_film_without_gap_or_overlap() {
        let t = table();
        assert_eq!(t[0].start, 0.0);
        assert_eq!(t.last().unwrap().end, cues::END_BEAT);
        for e in &t { assert!(e.start < e.end); }
        for w in t.windows(2) { assert_eq!(w[0].end, w[1].start); }
    }

    /// Things that bounce alike read as one thing: each gets its own weight.
    #[test]
    fn no_scene_uses_one_spring_more_than_twice() {
        for (name, src) in [
            ("kit", include_str!("kit.rs")),
            ("hook", include_str!("hook.rs")),
            ("bias", include_str!("bias.rs")),
            ("fan", include_str!("fan.rs")),
            ("hater", include_str!("hater.rs")),
            ("coach", include_str!("coach.rs")),
            ("finale", include_str!("finale.rs")),
        ] {
            let mut seen = std::collections::HashMap::new();
            for call in src.split("Spring::settle(").skip(1) {
                // the two arguments, without the closing parenthesis and what follows
                let args = call.split(").").next().unwrap_or(call);
                let n = seen.entry(args.to_string()).or_insert(0);
                *n += 1;
                assert!(*n <= 2, "{name}.rs: Spring::settle({args}) used {n} times");
            }
        }
    }
}
