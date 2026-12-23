//! Beats 0-8. A quiet morning: one mail about cake, and a harmless "Thanks!".
use super::art::{self, lerp, Mood};
use super::desk::{self, Screen};
use super::Scene;
use crate::{cues, palette as p};
use film::camera::Camera;
use film::engine::Ctx;
use film::time::{b, seg};
use film::{ease, spring};
use skia_safe::{Canvas, Point};

pub struct Morning;

/// Where the camera is when this scene hands over, so the next one starts there.
pub const LAST: (f32, f32, f32) = (960.0, 478.0, 1.36);

/// Typed letters of "Thanks!" at time `t`.
fn typed(t: f32) -> usize {
    let n = (t - b(cues::TYPE)) / b(0.25);
    if n < 0.0 { 0 } else { (n as usize + 1).min(7) }
}

/// Where the cursor's tip is.
fn pointer(t: f32) -> Point {
    let rest = Point::new(1520.0, 590.0);
    let field = Point::new(1300.0, 414.0);
    let off = Point::new(800.0, 700.0);
    // it wakes up when the mail lands, then heads for the buttons when the word is done
    let go = spring::Spring::settle(0.66, 0.6).act(t - b(cues::DING + 0.9), 0.07);
    let leave = ease::in_out_quint(seg(t, b(6.6), b(cues::CLICKING)));
    let at = Point::new(lerp(rest.x, field.x, go), lerp(rest.y, field.y, go));
    Point::new(lerp(at.x, off.x, leave), lerp(at.y, off.y, leave) + (t * 3.0).sin() * 8.0)
}

impl Scene for Morning {
    fn draw(&self, c: &Canvas, t: f32, ctx: &Ctx) {
        let mail = t - b(cues::DING);
        desk::wall(c, t, p::LILAC, Some((Point::new(960.0, 300.0), mail)));
        // wide on the sleepy room, then in on the mail, then slowly closer while typing
        let push = spring::Spring::settle(0.72, 1.0).step(mail - 0.15);
        let lean = ease::smooth(seg(t, b(cues::TYPE), b(cues::CLICKING)));
        let mut cam = Camera::at(
            lerp(960.0, LAST.0, push),
            lerp(lerp(540.0, 450.0, push), LAST.1, lean),
            lerp(lerp(0.97 + 0.06 * seg(t, 0.0, b(cues::DING)), 1.26, push), LAST.2, lean),
        );
        cam = cam.drift(t, 1.0, 0.7 * (1.0 - ease::smooth(seg(t, b(7.0), b(8.0))))).shaken(t, b(cues::DING) + 0.08, 14.0);
        let typed = typed(t);
        let screen = Screen { typed, mail, badge: 1, ..Default::default() };
        desk::room(c, ctx, &cam, t, mail, &screen);
        c.save();
        cam.apply(c);
        let key = if typed > 0 { t - b(cues::TYPE) - (typed - 1) as f32 * b(0.25) } else { 9.0 };
        let squash = 0.12 * spring::hit(key, 5.0, 14.0);
        // it shrinks to working size as it sets off, the size the next shot has
        let size = lerp(1.0, 0.62, ease::smooth(seg(t, b(6.6), b(cues::CLICKING))));
        art::cursor(c, t, pointer(t), size, -4.0, squash, if typed >= 7 { Mood::Happy } else { Mood::Calm });
        c.restore();
    }
    fn motion(&self, t: f32) -> f32 {
        let mail = t - b(cues::DING);
        if (0.0..0.4).contains(&mail) { 30.0 } else if t > b(6.6) { 22.0 } else { 3.0 }
    }
}
