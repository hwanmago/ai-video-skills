//! Beats 4-8. The clock flies off and the narrator walks into the spotlight. He is biased,
//! the ball tips the word to prove it, and he leaps: the camera follows him up.
use crate::palette;
use super::{art, hook, kit, Scene};
use film::camera::Camera;
use crate::cues;
use film::engine::Ctx;
use film::time::{b, seg};
use film::{ball, ease, fx, spring, theme};
use skia_safe::{Canvas, PathBuilder, Point};

pub struct Bias;

fn beam(c: &Canvas, from: Point, aim: f32) {
    let mut p = PathBuilder::new();
    p.move_to(from);
    p.line_to((from.x + aim - 260.0, 2100.0));
    p.line_to((from.x + aim + 260.0, 2100.0));
    p.close();
    c.draw_path(&p.detach(), &theme::fill(theme::alpha(palette::CREAM, 0.09)));
}

impl Scene for Bias {
    fn draw(&self, c: &Canvas, t: f32, ctx: &Ctx) {
        let age = t - b(cues::BIAS);
        let tip = t - b(cues::TIP);
        fx::ground(c, palette::PLUM, theme::alpha(palette::BLUSH, 0.45), t, Some((Point::new(780.0, 760.0), tip)));
        let mut cam = Camera::default().drift(t, 2.0, 1.1).shaken(t, b(cues::TIP), 26.0);
        cam.zoom *= 1.0 + 0.09 * ease::smooth(seg(age, 0.2, 1.7));
        c.save();
        cam.layer(c, 0.45);
        beam(c, Point::new(60.0, -80.0), 500.0 + (t * 2.0).sin() * 260.0);
        beam(c, Point::new(1020.0, -80.0), -500.0 + (t * 1.7 + 1.0).sin() * 260.0);
        fx::motes(c, t, 12, 110.0, theme::alpha(palette::BLUSH, 0.22), 22.0);
        c.restore();

        c.save();
        cam.apply(c);
        let s = kit::Say { size: 118.0, center: Point::new(540.0, 470.0), leading: 140.0, ink: palette::CREAM, mark: theme::alpha(palette::INK, 0.0), mark_ink: palette::CREAM, arrive: kit::Arrive::Snap };
        let top = kit::layout(ctx, &[&[("Our", 4.25), ("commentator", 4.5)]], &s);
        kit::say(c, ctx, t, &top, &s, &[]);
        let is = kit::layout(ctx, &[&[("is", 5.0)]], &kit::Say { center: Point::new(540.0, 610.0), ..s });
        kit::say(c, ctx, t, &is, &kit::Say { arrive: kit::Arrive::Rise, ..s }, &[]);
        let big = kit::Say { size: 300.0, center: Point::new(540.0, 800.0), ink: palette::BUTTER, mark_ink: palette::BUTTER, arrive: kit::Arrive::Drop, ..s };
        let word = kit::layout(ctx, &[&[("BIASED", 5.25)]], &big);
        let p = word[0].1;
        // the ball is heavy: the word sags from its left end and the letters slide after it
        let lean = 9.0 * spring::Spring::settle(0.26, 1.0).step(tip);
        let pivot = Point::new(p.rect.left, p.baseline);
        c.save();
        c.rotate(lean, Some(pivot));
        kit::word(c, ctx, t, "BIASED", &p, &big, false, b(5.25), |i, mut g| {
            let slide = spring::Spring::settle(0.4, 0.6).step(tip - 0.05 * (5 - i) as f32);
            g.dx += 9.0 * i as f32 * slide;
            g.dy += 30.0 * spring::kick(tip - 0.04 * (5 - i) as f32, 3.0, 7.0);
            g
        });
        let r = 64.0;
        let on = Point::new(p.rect.right - r - 10.0, p.baseline - p.size * 0.72 - r);
        if let Some(ball) = ball::drop_in(t, b(cues::TIP), Point::new(1200.0, 640.0), on, r) { ball::draw(c, ball); }
        c.restore();
        c.restore();

        // Mo walks up, reacts, crouches and leaps out of the top: the whip follows him
        let rise = spring::Spring::settle(0.44, 0.8).step(t - b(4.6));
        let mood = if tip < 0.0 { art::Mood::Plain } else if t < b(7.0) { art::Mood::Shock } else { art::Mood::Fan };
        let crouch = ease::smooth(seg(t, b(7.35), b(7.75))) * (1.0 - seg(t, b(7.75), b(7.85)));
        let leap = ease::in_cubic(seg(t, b(7.75), b(8.45)));
        let y = 1270.0 + 800.0 * (1.0 - rise) + 60.0 * crouch - 1500.0 * leap - 34.0 * spring::kick(tip, 2.0, 4.0);
        c.save();
        cam.layer(c, 1.25);
        fx::glow(c, Point::new(540.0, y), 420.0, palette::BUTTER, 0.16 + 0.07 * film::time::beat_pulse(t));
        art::mo(c, Point::new(540.0, y), 170.0, mood, t, 0.0, 0.22 * crouch - 0.3 * leap.min(0.6));
        c.restore();
        fx::confetti(c, Point::new(540.0, 1180.0), t - b(cues::FAN - 1.0), 40, 1300.0);

        // the thrown clock: it came through the lens and tumbles off over the top left
        let off = seg(age, 0.0, 0.42);
        if off < 1.0 {
            let (at, k, roll) = hook::thrown(b(cues::BIAS));
            let e = ease::out_cubic(off);
            c.save();
            c.translate((at.x - 900.0 * ease::in_quad(off), at.y - 1500.0 * ease::in_quad(off)));
            c.rotate(roll - 220.0 * e, None);
            let k = k * (1.0 - e) + 0.25 * e;
            c.scale((k, k));
            art::clock(c, Point::new(0.0, 0.0), hook::R, t, 0.0, 1.0, 0.0);
            c.restore();
        }
    }
    fn motion(&self, t: f32) -> f32 {
        let u = t - b(cues::BIAS);
        if u < 0.45 || (t - b(cues::TIP)).abs() < 0.3 || t > b(7.7) { 52.0 } else if u < 1.0 { 25.0 } else { 6.0 }
    }
}
