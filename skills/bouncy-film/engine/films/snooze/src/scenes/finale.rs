//! Beats 35-44. The coach's picture falls away, everyone has an opinion, the ball hits the
//! button, and the film ends where it began: you hit snooze. Again.
use crate::palette;
use super::{art, coach, kit, Scene};
use film::camera::Camera;
use crate::cues;
use film::engine::Ctx;
use film::soft::Soft;
use film::time::{b, seg};
use film::{ball, ease, fx, spring, theme};
use skia_safe::{Canvas, Color, Path, Point, Rect};

pub struct Finale;

const CLOCK: Point = Point { x: 540.0, y: 1100.0 };
const R: f32 = 245.0;

impl Scene for Finale {
    fn draw(&self, c: &Canvas, t: f32, ctx: &Ctx) {
        let smack = t - b(cues::SMACK_AGAIN);
        let again = t - b(cues::AGAIN);
        let button = Point::new(CLOCK.x, CLOCK.y - R * 1.22 - 40.0);
        if again < 0.3 {
            alarm(c, t, ctx, smack, button);
            // the sentence starts while the ball is still ringing on the button
            if smack > 0.0 { opening_words(c, t, ctx, palette::INK); }
        }
        if again >= 0.0 {
            c.save();
            if again < 0.3 {
                let radius = 2300.0 * ease::out_cubic(again / 0.3);
                c.clip_path(&Path::circle(button, radius.max(1.0), None), skia_safe::ClipOp::Intersect, true);
            }
            ending(c, t, ctx, again);
            c.restore();
        }
    }
    fn motion(&self, t: f32) -> f32 {
        if t < b(cues::AGAIN) + 0.5 { 45.0 } else if (t - b(cues::LAST_PERIOD)).abs() < 0.3 || (0.0..0.6).contains(&(t - b(42.0))) { 35.0 } else { 8.0 }
    }
    fn enter(&self) -> super::Enter { super::Enter::Drop }
}

/// An opinion: its words, the beat it flies in on, where it lands, its tilt and colours.
type Take = (&'static str, f64, f32, f32, f32, Color, Color);
const TAKES: [Take; 3] = [
    ("Legend!", 35.75, 330.0, 330.0, -8.0, palette::TANGERINE, palette::INK),
    ("Marry it.", 36.0, 730.0, 500.0, 7.0, palette::PLUM, palette::CREAM),
    ("Form: 10/10", 36.25, 540.0, 1456.0, -4.0, palette::PINE, palette::CREAM),
];

fn alarm(c: &Canvas, t: f32, ctx: &Ctx, smack: f32, button: Point) {
    fx::ground(c, palette::BUTTER, theme::alpha(palette::TANGERINE, 0.6), t, Some((button, smack)));
    let age = t - b(cues::FINALE);
    let mut cam = Camera::default().drift(t, 6.0, 1.1).shaken(t, b(cues::SMACK_AGAIN), 60.0);
    for take in TAKES { cam = cam.shaken(t, b(take.1) + 0.12, 22.0); }
    cam.zoom *= 1.0 + 0.1 * ease::smooth(seg(age, 0.0, 1.3));
    c.save();
    cam.layer(c, 0.45);
    fx::rays(c, CLOCK, 14, t * 0.3, theme::alpha(palette::TANGERINE, 0.16));
    c.restore();
    c.save();
    cam.apply(c);
    let grow = spring::Spring::settle(0.34, 0.75).step(age - 0.08);
    let ring = if smack < 0.0 { 1.0 } else { 0.0 };
    let press = if smack < 0.0 { 0.0 } else { 0.55 + 0.45 * spring::hit(smack, 3.0, 8.0) };
    // each opinion bumps the clock away from itself
    let (mut push, mut roll) = ((0.0, 0.0), 0.0);
    for (_, beat, x, y, ..) in TAKES {
        let k = spring::kick(t - b(beat) - 0.1, 2.2, 4.5);
        push = (push.0 + (540.0 - x).signum() * 80.0 * k, push.1 + (CLOCK.y - y).signum() * 50.0 * k);
        roll += (540.0 - x).signum() * 9.0 * k;
    }
    c.save();
    c.translate((CLOCK.x + push.0, CLOCK.y + R + push.1));
    let squash = 1.0 - 0.3 * spring::hit(smack, 3.2, 7.0) * if smack >= 0.0 { 1.0 } else { 0.0 };
    c.rotate(roll, None);
    c.scale((grow / squash.sqrt(), grow * squash));
    c.translate((-CLOCK.x, -CLOCK.y - R));
    ball::shadow(c, CLOCK.x, CLOCK.y + R * 1.2, R, 0.0);
    art::clock(c, CLOCK, R, t, ring, press, coach::OVERSLEPT);
    c.restore();

    // all three opinions at once, thrown in from their own sides, scattering when the ball lands
    for (i, (text, beat, x, y, tilt, bg, ink)) in TAKES.into_iter().enumerate() {
        let u = t - b(beat);
        if u <= 0.0 { continue; }
        let k = spring::Spring::settle(0.4 + 0.06 * i as f32, 0.55).step(u);
        let from = (if x < 540.0 { -500.0 } else { 1500.0 }, y + 200.0 * (i as f32 - 1.0));
        let fly = ease::in_cubic(seg(smack, 0.0, 0.3));
        let at = (from.0 + (x - from.0) * k + (x - 540.0) * 3.0 * fly, from.1 + (y - from.1) * k + (y - 900.0) * 2.2 * fly + 10.0 * (t * 3.0 + i as f32 * 2.0).sin());
        let line = ctx.fonts.black(96.0, text);
        let w = line.width + 96.0;
        let hit = spring::hit(u - 0.12, 2.8, 6.0) * if u >= 0.12 { 1.0 } else { 0.0 };
        c.save();
        c.translate(at);
        c.rotate(tilt + 40.0 * fly * tilt.signum() + 9.0 * spring::kick(u, 1.8, 3.5), None);
        let body = Soft { bulge: 26.0 * hit, sag: -14.0 * hit, ..Soft::new(Rect::from_xywh(-w / 2.0, -82.0, w, 164.0), 82.0) };
        kit::bubble(c, &body, bg, None);
        line.draw_with(c, -line.width / 2.0, 34.0, &theme::fill(ink), |g| film::text::Gx { dy: -16.0 * spring::kick(u - 0.1 - 0.03 * g.i as f32, 2.6, 6.0), ..Default::default() });
        c.restore();
    }

    let on = Point::new(button.x, button.y - 70.0);
    if let Some(ball) = ball::drop_in(t, b(cues::SMACK_AGAIN), Point::new(-90.0, 620.0), on, 76.0) { ball::draw(c, ball); }
    c.restore();
}

fn opening_words(c: &Canvas, t: f32, ctx: &Ctx, ink: Color) {
    let s = kit::Say { size: 132.0, center: Point::new(540.0, 440.0), leading: 140.0, ink, mark: theme::alpha(palette::INK, 0.0), mark_ink: ink, arrive: kit::Arrive::Flop };
    let laid = kit::layout(ctx, &[&[("YOU", 38.5), ("HIT", 38.6), ("SNOOZE", 38.7)]], &s);
    kit::say(c, ctx, t, &laid, &s, &[]);
}

fn ending(c: &Canvas, t: f32, ctx: &Ctx, again: f32) {
    let stop = t - b(cues::LAST_PERIOD);
    fx::ground(c, palette::TANGERINE, theme::alpha(palette::BUTTER, 0.7), t, Some((Point::new(880.0, 800.0), stop)));
    let mut cam = Camera::default().drift(t, 7.0, 1.0).shaken(t, b(cues::AGAIN) + 0.12, 40.0).shaken(t, b(cues::LAST_PERIOD), 16.0);
    cam.zoom *= 1.12 - 0.1 * ease::out_cubic(again / 1.4);
    c.save();
    cam.layer(c, 0.35);
    fx::rays(c, Point::new(540.0, 1120.0), 16, -t * 0.12, theme::alpha(palette::BUTTER, 0.26));
    fx::motes(c, t, 12, 90.0, theme::alpha(palette::CREAM, 0.28), 24.0);
    c.restore();
    c.save();
    cam.apply(c);
    opening_words(c, t, ctx, palette::INK);
    let s = kit::Say { size: 282.0, center: Point::new(498.0, 700.0), leading: 140.0, ink: palette::CREAM, mark: theme::alpha(palette::INK, 0.0), mark_ink: palette::CREAM, arrive: kit::Arrive::Drop };
    let laid = kit::layout(ctx, &[&[("AGAIN", cues::AGAIN)]], &s);
    let p = laid[0].1;
    let under = |i: usize| 40.0 * spring::kick(stop - 0.035 * (4 - i.min(4)) as f32, 2.3, 4.0);
    let line = ctx.fonts.black(p.size, "AGAIN");
    for (dy, color) in [(12.0, palette::INK), (0.0, palette::CREAM)] {
        line.draw_with(c, p.x, p.baseline + dy, &theme::fill(color), |g| {
            let mut x = kit::arrival(kit::Arrive::Drop, again, g.i, p.size);
            x.dy += under(g.i) + 7.0 * (t * 2.4 - g.i as f32 * 0.7).sin() * seg(again, 0.6, 0.9);
            x
        });
    }
    let r = 44.0;
    let at = Point::new(p.rect.right + r + 8.0, p.baseline - r + 8.0);
    if let Some(mut ball) = ball::drop_in(t, b(cues::LAST_PERIOD), Point::new(1200.0, at.y - 40.0), at, r) {
        ball.y += under(4);
        ball::draw(c, ball);
    }

    // back to the same room, asleep again
    let card = t - b(cues::AGAIN) - 0.25;
    if card > 0.0 {
        let up = spring::Spring::settle(0.7, 0.75).step(card);
        c.save();
        c.translate((0.0, 1100.0 * (1.0 - up)));
        c.translate((540.0, 1175.0));
        c.scale((0.9, 0.9));
        c.rotate(-8.0 * (1.0 - up) + 0.8 * (t * 1.6).sin(), None);
        c.translate((-540.0, -700.0));
        kit::replay(c, ctx, t, 9.0, coach::OVERSLEPT + 9.0, 1.0 + 0.12 * ease::smooth(seg(card, 0.3, 2.0)), Point::new(236.0, 344.0), |c| {
            // the z's are back
            for i in 0..3 {
                let a = card - 0.35 - 0.3 * i as f32;
                if a > 0.0 {
                    let k = spring::Spring::settle(0.32 + 0.05 * i as f32, 0.7).step(a);
                    ctx.fonts.black((54.0 + 20.0 * i as f32) * k, "z").draw(c, 330.0 + 64.0 * i as f32 + 10.0 * (a * 3.0).sin(), 260.0 - 60.0 * i as f32 - 26.0 * a, &theme::fill(palette::INK));
                }
            }
        });
        c.restore();
    }
    let peek = t - b(42.0);
    if peek > -0.1 {
        let up = spring::Spring::settle(0.45, 0.6).act(peek, 0.08);
        art::mo(c, Point::new(190.0, 1500.0 + 500.0 * (1.0 - up)), 76.0, art::Mood::Fan, t, kit::talking(t, 42.0, 42.2), 0.14 * spring::hit(peek - 0.15, 3.0, 7.0).max(0.0));
        let k = spring::Spring::settle(0.34, 0.5).step(peek - 0.1);
        if k > 0.01 {
            c.save();
            c.translate((300.0, 1468.0));
            c.scale((k, k));
            c.rotate(-3.0 + 1.5 * (t * 2.6).sin(), None);
            let text = ctx.fonts.black(84.0, "Legend.");
            let body = Soft { sag: 16.0 * spring::kick(peek - 0.1, 2.4, 4.0), ..Soft::new(Rect::from_xywh(0.0, -62.0, text.width + 88.0, 128.0), 64.0) };
            kit::bubble(c, &body, palette::CREAM, None);
            text.draw(c, 44.0, 32.0, &theme::fill(palette::INK));
            c.restore();
        }
    }
    c.restore();
}
