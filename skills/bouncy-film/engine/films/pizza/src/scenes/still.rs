//! Beats 21-25. Silence. The slice alone, very close, checking both ways.
use super::kit::{self, pt};
use super::{chase, standoff, Scene};
use crate::cues;
use film::engine::Ctx;
use film::time::{b, seg};
use film::{ease, spring};
use skia_safe::{Canvas, Rect};

pub struct Still;

impl Scene for Still {
    fn draw(&self, c: &Canvas, t: f32, _ctx: &Ctx) {
        let mut cam = standoff::camera(t);
        cam.zoom *= 1.0 + 0.09 * ease::smooth(seg(t, b(cues::PAUSE), b(cues::STRIKE)));
        let dart = |at: f64| ease::out_back(seg(t, b(at), b(at) + 0.12), 1.8);
        let look = -0.9 * dart(21.7) + 1.8 * dart(23.0) - 0.9 * dart(24.2);
        let blink = 1.0 - (spring::hit(t - b(22.6), 0.0, 14.0) * if t > b(22.6) { 1.0 } else { 0.0 });
        let dread = ease::out_back(seg(t, b(24.45), b(24.7)), 3.0);
        c.save();
        cam.apply(c);
        kit::defocus(c, 15.0, |c| standoff::top_down(c, t));
        standoff::prey(c, t, blink.max(0.05) + 0.28 * dread, (look, -0.6 * dread));
        kit::steam(c, t, pt(standoff::slice_x(t), 820.0), 0.7, -1.0, 0.2);
        // they are coming
        chase::grab(c, t);
        c.restore();
        // the edges of the lens close in on the silence
        let hush = ease::smooth(seg(t, b(cues::PAUSE), b(cues::PAUSE) + 0.6));
        let edge = [film::theme::alpha(crate::palette::INK, 0.0), film::theme::alpha(crate::palette::INK, 0.82 * hush)];
        c.draw_rect(Rect::from_wh(1080.0, 1920.0), &kit::rad(pt(540.0, 930.0), 1100.0, &[edge[0], edge[0], edge[1]]));
    }
    fn motion(&self, t: f32) -> f32 { if t > b(24.6) { 56.0 } else { 3.0 } }
}
