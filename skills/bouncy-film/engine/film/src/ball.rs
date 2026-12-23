//! The ball: the film's full stop. Flat studio shading, ink outline, squash and stretch.
#![allow(deprecated)] // gradient_shader is deprecated but still the short form
use crate::theme::{self, alpha, fill, mix, stroke};
use skia_safe::{gradient_shader, Canvas, Point, Rect, TileMode};

#[derive(Clone, Copy)]
pub struct Ball {
    pub x: f32,
    pub y: f32,
    pub r: f32,
    /// vertical scale: under 1 squashes, over 1 stretches. Area is preserved.
    pub stretch: f32,
}

pub fn draw(c: &Canvas, ball: Ball) {
    let Ball { x, y, r, stretch } = ball;
    if r < 0.5 { return; }
    c.save();
    // squash around the bottom point so a ball on a surface stays on it
    c.translate((x, y + r));
    c.scale((1.0 / stretch.sqrt(), stretch));
    c.translate((0.0, -r));
    let mut p = fill(theme::TANGERINE);
    let cols = [mix(theme::TANGERINE, theme::BUTTER, 0.55), theme::TANGERINE, mix(theme::TANGERINE, theme::PLUM, 0.28)];
    p.set_shader(gradient_shader::radial(Point::new(-r * 0.35, -r * 0.45), r * 1.75, cols.as_ref(), [0.0, 0.5, 1.0].as_ref(), TileMode::Clamp, None, None));
    c.draw_circle((0.0, 0.0), r, &p);
    c.draw_circle((0.0, 0.0), r, &stroke(theme::INK, (r * 0.13).max(4.0)));
    // seam and glint make rotation and volume read at phone size
    let mut seam = stroke(alpha(theme::CREAM, 0.9), r * 0.11);
    seam.set_anti_alias(true);
    c.draw_arc(Rect::new(-r * 1.5, -r * 0.55, r * 0.15, r * 0.95), -48.0, 80.0, false, &seam);
    c.draw_oval(Rect::from_xywh(-r * 0.52, -r * 0.66, r * 0.42, r * 0.26), &fill(alpha(theme::CREAM, 0.95)));
    c.restore();
}

/// Soft contact shadow under a ball that is `height` px above the floor.
pub fn shadow(c: &Canvas, x: f32, floor: f32, r: f32, height: f32) {
    let k = 1.0 / (1.0 + height.max(0.0) / (r * 2.0));
    c.draw_oval(Rect::new(x - r * (0.6 + 0.4 * k), floor - r * 0.16, x + r * (0.6 + 0.4 * k), floor + r * 0.16), &fill(alpha(theme::INK, 0.28 * k)));
}

/// A ball that falls from `from` and reaches `to` exactly at `land`, then gives two
/// small hops. Picture and sound share `land`, so the thud is on the frame.
pub fn drop_in(t: f32, land: f32, from: Point, to: Point, r: f32) -> Option<Ball> {
    let fall = 0.42;
    let u = t - (land - fall);
    if u < 0.0 { return None; }
    if t < land - 1e-4 {
        let k = u / fall;
        let y = from.y + (to.y - from.y) * k * k;
        return Some(Ball { x: from.x + (to.x - from.x) * k, y, r, stretch: 1.0 + 0.28 * k });
    }
    let a = t - land;
    let squash = 1.0 - 0.42 * crate::spring::hit(a, 4.2, 11.0).max(-0.35);
    // two hops, each shorter and lower than the last
    let hop = |a: f32, start: f32, len: f32, high: f32| {
        let k = (a - start) / len;
        if (0.0..1.0).contains(&k) { high * 4.0 * k * (1.0 - k) } else { 0.0 }
    };
    let h = hop(a, 0.06, 0.24, r * 1.5) + hop(a, 0.30, 0.14, r * 0.45);
    Some(Ball { x: to.x, y: to.y - h, r, stretch: squash })
}

/// An arc from `from` to `to` that arrives exactly at `land`.
pub fn fly(t: f32, take_off: f32, land: f32, from: Point, to: Point, lift: f32, r: f32) -> Ball {
    let k = crate::time::seg(t, take_off, land);
    let a = t - land;
    let stretch = if t < land - 1e-4 { 1.0 + 0.16 * (1.0 - 4.0 * k * (1.0 - k)) } else { 1.0 - 0.42 * crate::spring::hit(a, 4.2, 11.0).max(-0.35) };
    Ball { x: from.x + (to.x - from.x) * k, y: from.y + (to.y - from.y) * k - lift * 4.0 * k * (1.0 - k), r, stretch }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cues::{Sfx, CUES};
    /// Every ball cue in the sound list is the frame on which the ball reaches its spot.
    #[test]
    fn ball_lands_on_the_cue_beat() {
        let (from, to) = (Point::new(900.0, -100.0), Point::new(500.0, 1200.0));
        for &(beat, sfx) in CUES.iter().filter(|c| matches!(c.1, Sfx::Plop | Sfx::Smack)) {
            let land = crate::time::b(beat);
            let at = drop_in(land, land, from, to, 40.0).unwrap();
            let before = drop_in(land - 1.0 / 60.0, land, from, to, 40.0).unwrap();
            assert!((at.y - to.y).abs() < 0.5, "{sfx:?} at beat {beat}");
            assert!(before.y < to.y - 20.0, "{sfx:?} at beat {beat} arrived early");
            let arc = fly(land, land - 0.4, land, from, to, 200.0, 40.0);
            assert!((arc.y - to.y).abs() < 0.5 && (arc.x - to.x).abs() < 0.5);
        }
    }
}
