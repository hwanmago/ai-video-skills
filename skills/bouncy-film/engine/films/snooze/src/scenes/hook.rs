//! Beats 0-4. The promise is on screen from the first frame: you hit snooze. The ball slaps
//! the button, the words nod off, and the clock is thrown at the lens.
use crate::palette;
use super::{art, kit, Scene};
use film::camera::Camera;
use crate::cues;
use film::engine::Ctx;
use film::text::Gx;
use crate::cues::B;
use film::time::{b, seg};
use film::{ball, ease, fx, spring, theme};
use skia_safe::{Canvas, Point};

pub struct Hook;

pub const CLOCK: Point = Point { x: 540.0, y: 1190.0 };
pub const R: f32 = 245.0;

/// The clock leaving: wind-up, then straight at the lens. Returns centre, scale and roll.
pub fn thrown(t: f32) -> (Point, f32, f32) {
    let leave = seg(t, b(3.3), b(cues::BIAS));
    let k = ease::in_back(leave, 1.8);
    let at = Point::new(CLOCK.x, CLOCK.y + (960.0 - CLOCK.y) * k);
    (at, 1.0 + 6.2 * k.max(-0.035), 80.0 * k)
}

impl Scene for Hook {
    fn draw(&self, c: &Canvas, t: f32, ctx: &Ctx) {
        let smack = b(cues::SMACK);
        let after = t - smack;
        fx::ground(c, palette::PAPER, theme::alpha(palette::INK, 0.30), t, Some((Point::new(540.0, 850.0), after)));
        let mut cam = Camera::default().drift(t, 1.0, 1.0).shaken(t, smack, 30.0);
        cam.zoom *= 1.0 + 0.07 * ease::smooth(seg(t, 0.0, b(3.3)));
        c.save();
        cam.layer(c, 0.4);
        fx::rays(c, Point::new(540.0, 1190.0), 14, t * 0.22, theme::alpha(palette::TANGERINE, 0.13));
        fx::motes(c, t, 9, 60.0, theme::alpha(palette::BUTTER, 0.35), 34.0);
        c.restore();

        c.save();
        cam.apply(c);
        // the sleeper's z's once it is quiet, each lighter than the last
        for i in 0..3 {
            let age = after - 0.25 - i as f32 * 0.22;
            if age > 0.0 {
                let k = ease::out_cubic(age / 1.1);
                let at = (810.0 + 66.0 * i as f32 + (age * 3.0).sin() * 18.0, 1150.0 - 92.0 * i as f32 - 90.0 * k);
                let pop = spring::Spring::settle(0.33 + 0.07 * i as f32, 0.6).step(age);
                ctx.fonts.black((60.0 + 22.0 * i as f32) * pop, "z").draw(c, at.0, at.1, &theme::fill(palette::INK));
            }
        }

        let s = kit::Say { size: 215.0, center: Point::new(540.0, 560.0), leading: 232.0, ink: palette::INK, mark: theme::alpha(palette::INK, 0.0), mark_ink: palette::INK, arrive: kit::Arrive::Drop };
        let tang = kit::Say { ink: palette::TANGERINE, mark_ink: palette::TANGERINE, arrive: kit::Arrive::Flop, ..s };
        let laid = kit::layout(ctx, &[&[("YOU", 0.0), ("HIT", 0.0)], &[("SNOOZE", 1.0)]], &s);
        let hit = spring::hit(after, 2.4, 8.0) * if after >= 0.0 { 1.0 } else { 0.0 };
        for (w, p) in &laid {
            if w.0 == "SNOOZE" {
                // each letter dozes off a little later than the one before, then the full stop wakes it
                let wake = t - b(cues::HOOK_PERIOD);
                kit::word(c, ctx, t, w.0, p, &tang, false, b(w.1), |i, mut g| {
                    let doze = ease::smooth(seg(t, b(2.2) + i as f32 * 0.06, b(2.9) + i as f32 * 0.06));
                    let jolt = if wake >= 0.0 { spring::Spring::settle(0.3, 0.7).step(wake - i as f32 * 0.04) } else { 0.0 };
                    let sag = doze * (1.0 - jolt);
                    g.dy += 46.0 * sag * (0.4 + 0.6 * (i % 3) as f32 / 2.0);
                    g.rot += 15.0 * sag * if i % 2 == 0 { 1.0 } else { -0.6 };
                    g
                });
            } else {
                // "YOU HIT" is already there on frame one, so the opening frame reads
                let i0 = if w.0 == "HIT" { 3 } else { 0 };
                kit::word(c, ctx, t, w.0, p, &s, false, -1.0, |i, mut g: Gx| {
                    g.dy += -38.0 * hit * (1.0 + ((i + i0) % 2) as f32 * 0.5) + 6.0 * (t * 2.6 - (i + i0) as f32 * 0.5).sin();
                    g
                });
            }
        }
        c.restore();

        let (at, k, roll) = thrown(t);
        c.save();
        cam.apply(c);
        let ring = if after < 0.0 { 1.0 } else { 0.0 };
        let press = if after < 0.0 { 0.0 } else { 0.55 + 0.45 * spring::hit(after, 3.0, 8.0) };
        ball::shadow(c, CLOCK.x, CLOCK.y + R * 1.2, R, (CLOCK.y - at.y).abs() * 4.0);
        let squash = 0.17 * spring::hit(after, 3.0, 7.5) * if after >= 0.0 { 1.0 } else { 0.0 } + 0.02 * (t * 4.2).sin();
        c.translate(at);
        c.rotate(roll, None);
        c.scale((k * (1.0 + squash * 0.7), k * (1.0 - squash)));
        art::clock(c, Point::new(0.0, 0.0), R, t, ring, press, 0.0);
        c.restore();

        // the ball hits the button, bounces off and becomes the full stop
        let end = &laid[2].1;
        let r = 40.0;
        let period = Point::new(end.rect.right + r + 6.0, end.baseline - r);
        let button = Point::new(CLOCK.x, CLOCK.y - R * 1.22 - 40.0 - 62.0);
        let take_off = smack + 0.05;
        let shot = if t <= take_off {
            ball::drop_in(t, smack, Point::new(960.0, 180.0), button, 68.0)
        } else {
            let mut ball = ball::fly(t, take_off, b(cues::HOOK_PERIOD), button, period, 150.0, r);
            ball.r = 68.0 + (r - 68.0) * ease::smooth(seg(t, take_off, take_off + 0.25));
            Some(ball)
        };
        if let Some(ball) = shot {
            c.save();
            cam.apply(c);
            ball::draw(c, ball);
            c.restore();
        }
    }
    fn motion(&self, t: f32) -> f32 {
        if t > b(3.4) { 56.0 } else if t > b(cues::SMACK) - 0.4 && t < b(cues::HOOK_PERIOD) { 45.0 } else if t < b(cues::SMACK) { 14.0 } else if t < B { 30.0 } else { 5.0 }
    }
}
