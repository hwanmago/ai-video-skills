//! Beats 8-14. The cursor means to press "Reply". It drifts. Click. Then nobody breathes.
use super::art::{self, lerp, Mood};
use super::desk::{self, Screen, REPLY, REPLY_ALL};
use super::{morning, Scene};
use crate::{cues, palette as p};
use film::camera::Camera;
use film::engine::Ctx;
use film::theme::{alpha, fill};
use film::time::{b, seg};
use film::{ease, spring};
use skia_safe::{Canvas, Point, Rect};

pub struct Click;

/// The camera on the two buttons.
pub fn camera(t: f32) -> Camera {
    let close = spring::Spring::settle(0.74, 0.9).step(t - b(cues::CLICKING));
    let punch = 0.14 * spring::hit(t - b(cues::CLICK), 2.2, 7.0) * if t >= b(cues::CLICK) { 1.0 } else { 0.0 };
    // in the pause it backs away, very slowly, then winds up toward the next cut
    let back = ease::smooth(seg(t, b(cues::PAUSE), b(cues::RACE)));
    let zoom = lerp(morning::LAST.2, 2.2, close) * (1.0 + punch) * (1.0 - 0.09 * back);
    let creep = ease::smooth(seg(t, b(cues::DRIFT + 0.75), b(cues::CLICK)));
    let mut cam = Camera::at(lerp(morning::LAST.0, 975.0, close) + 30.0 * creep * (1.0 - back), lerp(morning::LAST.1, 590.0, close), zoom * (1.0 + 0.05 * creep * (1.0 - back)));
    cam.rot = -1.6 * creep * (1.0 - seg(t, b(cues::CLICK), b(cues::CLICK) + 0.1)) + 1.4 * spring::kick(t - b(cues::CLICK), 1.6, 3.0);
    cam.shaken(t, b(cues::CLICK), 26.0)
}

/// The tip of the cursor, and how far it has been squashed.
pub fn pointer(t: f32) -> (Point, f32) {
    let from = Point::new(800.0, 700.0);
    let good = Point::new(REPLY.center_x() + 80.0, REPLY.center_y() + 22.0);
    let bad = Point::new(REPLY_ALL.center_x() + 140.0, REPLY_ALL.center_y() + 10.0);
    let a = spring::Spring::settle(0.6, 0.55).step(t - b(cues::CLICKING));
    // the slow, fatal drift
    let d = ease::smoother(seg(t, b(cues::DRIFT + 0.9), b(cues::CLICK - 0.35)));
    let wind = ease::smooth(seg(t, b(cues::CLICK - 0.5), b(cues::CLICK - 0.1))) * (1.0 - seg(t, b(cues::CLICK - 0.1), b(cues::CLICK)));
    let at = Point::new(lerp(lerp(from.x, good.x, a), bad.x, d), lerp(lerp(from.y, good.y, a), bad.y, d) - 44.0 * wind - 26.0 * (std::f32::consts::PI * d).sin());
    let hit = t - b(cues::CLICK);
    let squash = if hit >= 0.0 { 0.24 * spring::hit(hit, 3.6, 9.0) } else { -0.08 * wind };
    (at, squash)
}

pub fn screen(t: f32) -> Screen<'static> {
    let hit = t - b(cues::CLICK);
    let d = seg(t, b(cues::DRIFT + 0.9), b(cues::CLICK - 0.35));
    let near = ease::smooth(seg(t, b(cues::CLICKING + 0.3), b(cues::DRIFT)));
    let over_bad = ease::smooth(seg(d, 0.5, 0.9));
    // the wrong button swells to meet the cursor, as if it had been waiting
    let swell = spring::Spring::settle(0.35, 0.5).step(t - b(cues::CLICK - 0.75));
    let held = if hit >= 0.0 { 1.0 - ease::out_cubic(hit / 0.3) * 0.6 } else { 0.0 };
    Screen { typed: 7, hover: (near * (1.0 - over_bad), over_bad * (0.6 + 0.6 * swell) * (1.0 - held)), press: (0.0, held), ..Default::default() }
}

impl Scene for Click {
    fn draw(&self, c: &Canvas, t: f32, ctx: &Ctx) {
        let hit = t - b(cues::CLICK);
        desk::wall(c, t, p::LILAC, Some((Point::new(1230.0, 720.0), hit)));
        let cam = camera(t);
        desk::room(c, ctx, &cam, t, hit, &screen(t));
        c.save();
        cam.apply(c);
        let (at, squash) = pointer(t);
        art::smack_marks(c, Point::new(at.x, at.y), hit, 70.0);
        let mood = if hit >= b(1.0) { Mood::Sweat } else if hit >= 0.0 { Mood::Wide } else if t > b(cues::CLICK - 0.8) { Mood::Happy } else { Mood::Calm };
        art::cursor(c, t, at, 0.62, -4.0, squash, mood);
        c.restore();
        // the room holds its breath
        let hush = ease::smooth(seg(t, b(cues::PAUSE), b(cues::PAUSE + 0.5)));
        c.draw_rect(Rect::from_wh(1920.0, 1080.0), &fill(alpha(p::INK, 0.16 * hush)));
        let said = t - b(cues::SENT);
        if said > 0.0 {
            let pop = spring::Spring::settle(0.46, 0.4).step(said);
            art::pill(c, ctx, Point::new(800.0, 968.0), 92.0, "Sent to 412 people.", p::INK, p::PAPER, pop, -1.2 * (1.0 - pop));
        }
    }
    fn motion(&self, t: f32) -> f32 {
        let hit = t - b(cues::CLICK);
        if t < b(cues::CLICKING) + 0.45 || (-0.1..0.3).contains(&hit) { 24.0 } else { 3.0 }
    }
}
