//! Beats 16-27. Second reading, and the camera is inside the room. "nap" sags and drips
//! into the pillow, silence, a ring floats down, and MARRIAGE lands hard enough to shake
//! the walls.
use crate::palette;
use super::{art, kit, Scene};
use film::camera::Camera;
use crate::cues;
use film::engine::Ctx;
use film::soft::Soft;
use film::time::{b, seg};
use film::{ball, ease, fx, goo, spring, theme};
use skia_safe::{Canvas, Point, Rect};

pub struct Hater;

/// Where the ring comes to rest on screen, and so where it rolls from.
pub const PILLOW: Point = Point { x: 330.0, y: 1240.0 };

impl Scene for Hater {
    fn draw(&self, c: &Canvas, t: f32, ctx: &Ctx) {
        let start = b(cues::HATER);
        let age = t - start;
        let (pause, ring_at) = (b(cues::PAUSE), b(cues::RING));
        let married = t - ring_at;
        let slam = b(23.5) + 0.12;
        let boom = t - slam;

        // the room, drawn large: the camera is inside the picture now
        let mut cam = Camera::default().drift(t, 4.0, 1.2).shaken(t, ring_at, 24.0).shaken(t, slam, 70.0);
        cam.zoom *= 1.0 + 0.14 * ease::smooth(seg(t, start, pause)) + 0.12 * ease::smooth(seg(t, pause, ring_at)) - 0.20 * spring::Spring::settle(0.45, 0.6).step(married);
        cam.rot += -2.2 * ease::smooth(seg(t, pause, ring_at)) * (1.0 - seg(t, ring_at, ring_at + 0.2)) + 3.0 * spring::kick(boom, 1.8, 3.5);
        c.draw_color(palette::INK, None);
        c.save();
        cam.apply(c);
        c.translate((540.0 - 290.0 * 2.0, 1330.0 - 390.0 * 2.0));
        c.scale((2.0, 2.0));
        let u = t - start - 0.15;
        art::bedroom(c, t, u, 0.0);
        c.restore();
        // night over the room until the ring, warm after it
        let warm = ease::smooth(seg(married, 0.0, 0.3));
        let night = theme::alpha(theme::mix(palette::PINE, palette::PLUM, 0.35), 0.58);
        let spread = 2000.0 * ease::out_cubic(seg(married, 0.0, 0.4));
        let day = skia_safe::Path::circle(PILLOW, spread.max(1.0), None);
        for (op, tint) in [(skia_safe::ClipOp::Difference, night), (skia_safe::ClipOp::Intersect, theme::alpha(palette::TANGERINE, 0.34))] {
            c.save();
            if married > 0.0 { c.clip_path(&day, op, true); }
            if married > 0.0 || op == skia_safe::ClipOp::Difference {
                c.draw_rect(Rect::from_wh(1080.0, 1920.0), &theme::fill(tint));
            }
            c.restore();
        }
        c.save();
        cam.layer(c, 1.15);
        // moonlight on the sleeper, breathing with him
        fx::glow(c, Point::new(330.0, 1250.0), 380.0 + 30.0 * (t * 3.2).sin(), palette::CREAM, 0.20 * (1.0 - warm));
        if married < 0.0 {
            // thin slanted rain of gloom behind the words
            fx::stripes(c, 24.0, 190.0, t * 55.0, theme::alpha(palette::CREAM, 0.03));
        } else {
            fx::rays(c, Point::new(540.0, 620.0), 18, t * 0.15, theme::alpha(palette::BUTTER, 0.09 * (1.0 - 0.6 * seg(boom, 0.4, 1.2))));
            fx::glow(c, Point::new(540.0, 600.0), 560.0, palette::TANGERINE, 0.22 + 0.3 * (1.0 - seg(boom, 0.0, 0.5)) * if boom >= 0.0 { 1.0 } else { 0.0 });
        }
        fx::motes(c, t, 8, 40.0, theme::alpha(palette::BLUSH, 0.16), 30.0);
        // a ripple on each beat of the silence, so the wait has a pulse
        for i in 0..2 {
            let k = (t - pause - i as f32 * 0.45) / 0.9;
            if (0.0..1.0).contains(&k) && married < 0.0 {
                c.draw_circle(PILLOW, 80.0 + 500.0 * ease::out_cubic(k), &theme::stroke(theme::alpha(palette::CREAM, 0.35 * (1.0 - k)), 10.0));
            }
        }
        c.restore();

        let droop = ease::in_quad(seg(t, b(18.9), pause));
        if married < 0.0 {
            // the bubble hangs from the top, sags with its own word, and lets go
            let come = t - b(16.8);
            let gone = ease::in_back(seg(t, pause - 0.02, pause + 0.24), 1.6);
            if come > 0.0 && gone < 1.0 {
                let k = spring::Spring::settle(0.36, 0.7).step(come);
                let body = Soft {
                    sag: 24.0 * spring::kick(come - 0.04, 2.1, 4.0) + 110.0 * droop,
                    bulge: 18.0 * spring::kick(come, 2.6, 5.0) - 14.0 * droop,
                    lean: 8.0 * (t * 2.2).sin(),
                    ..Soft::new(Rect::new(90.0, 440.0, 990.0, 800.0 + 40.0 * droop), 90.0)
                };
                // a drop gathers under the word and stretches towards the sleeper
                let fall = seg(t, b(18.9), pause + 0.1);
                if fall > 0.0 {
                    let top = Point::new(560.0, body.rect.bottom + body.sag * 0.7);
                    let end = Point::new(560.0 - 260.0 * ease::in_quad(fall), top.y + 350.0 * ease::in_cubic(fall));
                    let left = (1.0 - seg(t, pause - 0.05, pause + 0.16)).max(0.0);
                    let mut segs = vec![goo::drop(top, 70.0 * (1.0 - gone) * left), goo::drop(end, 48.0 * left)];
                    if left >= 1.0 { goo::strand(&mut segs, top, end, 48.0, 32.0 * (1.0 - fall), 30.0); }
                    goo::draw(c, &segs, palette::PLUM, 34.0);
                }
                c.save();
                c.translate((0.0, -780.0 * (1.0 - k) - 950.0 * gone));
                kit::bubble(c, &body, palette::PLUM, None);
                let s = kit::Say { size: 150.0, center: Point::new(540.0, 620.0), leading: 156.0, ink: palette::CREAM, mark: palette::BUTTER, mark_ink: palette::INK, arrive: kit::Arrive::Flop };
                let laid = kit::layout(ctx, &[&[("This", 17.0), ("isn't", 17.5)], &[("a", 18.0), ("nap", 18.5)]], &s);
                for (w, p) in &laid {
                    let marked = t >= b(w.1) && t < b(w.1) + if w.0 == "nap" { 1.0 } else { 0.22 };
                    if w.0 == "nap" {
                        // the word nods off: it sinks, leans and its letters melt one after another
                        let sink = droop * 70.0;
                        let q = kit::Placed { baseline: p.baseline + sink, rect: p.rect.with_offset((0.0, sink)), ..*p };
                        c.save();
                        c.rotate(9.0 * droop, Some(Point::new(q.rect.left, q.baseline)));
                        kit::word(c, ctx, t, w.0, &q, &s, marked && droop < 0.2, b(w.1), |i, mut g| {
                            let d = ease::in_quad(seg(t, b(18.9) + 0.07 * i as f32, pause));
                            g.dy += 40.0 * d * i as f32;
                            g.sy *= 1.0 + 0.45 * d;
                            g.sx *= 1.0 - 0.12 * d;
                            g.rot += 10.0 * d * i as f32;
                            g
                        });
                        c.restore();
                    } else {
                        kit::word(c, ctx, t, w.0, p, &s, marked, b(w.1), |_, mut g| {
                            g.dy += 14.0 * droop;
                            g
                        });
                    }
                }
                let nap = laid[3].1;
                let r = 32.0;
                let at = Point::new(nap.rect.right + r + 12.0, nap.baseline - r);
                if let Some(mut ball) = ball::drop_in(t, b(19.25), Point::new(1200.0, at.y - 30.0), at, r) {
                    ball.y += 150.0 * droop;
                    ball.x += 20.0 * droop;
                    ball::draw(c, ball);
                }
                c.restore();
            }
        }

        // the ring floats down in silence, rocking, and lands on the beat
        let fall = seg(t, pause + 0.15, ring_at);
        if t > pause + 0.15 && t < b(cues::COACH) {
            let y = 240.0 + (PILLOW.y - 240.0) * (0.35 * fall + 0.65 * ease::in_cubic(fall));
            let bounce = if married > 0.0 { 110.0 * spring::kick(married, 1.6, 5.0).abs() } else { 0.0 };
            let x = PILLOW.x + (t * 6.0).sin() * 90.0 * (1.0 - fall);
            fx::glow(c, Point::new(x, y - bounce), 200.0, palette::BUTTER, 0.35);
            c.save();
            c.translate((x, y - bounce));
            c.rotate((1.0 - fall) * (t * 5.0).sin() * 34.0, None);
            let squash = 0.3 * spring::hit(married, 3.0, 8.0) * if married >= 0.0 { 1.0 } else { 0.0 };
            c.scale((1.0 + squash, 1.0 - squash));
            art::ring(c, Point::new(0.0, 0.0), 86.0);
            c.restore();
        }
        if married > 0.0 {
            for i in 0..9 {
                let k = married - i as f32 * 0.09;
                if k > 0.0 {
                    let x = 90.0 + 112.0 * i as f32 + (k * 4.0 + i as f32).sin() * 34.0;
                    let y = 1520.0 - 560.0 * ease::out_cubic(k / 2.0) - 30.0 * (i % 3) as f32;
                    let size = (34.0 + 14.0 * (i % 2) as f32) * spring::Spring::settle(0.3, 0.45 + 0.05 * (i % 4) as f32).step(k);
                    art::heart(c, Point::new(x, y), size, palette::BLUSH);
                }
            }
        }

        fx::confetti(c, Point::new(540.0, 900.0), boom, 90, 2300.0);
        // "It's a" drifts in; MARRIAGE drops on it like a safe
        let said = t - b(22.35);
        if said > 0.0 {
            let k = spring::Spring::settle(0.42, 0.6).step(said);
            let under = spring::kick(boom, 2.0, 3.6);
            let body = Soft {
                sag: 120.0 * under,
                bulge: 18.0 * spring::hit(boom, 2.6, 6.0) * if boom >= 0.0 { 1.0 } else { 0.0 } + 16.0 * spring::kick(said, 2.3, 4.5),
                lift: -30.0 * under,
                ..Soft::new(Rect::new(64.0, 430.0 + 40.0 * under.max(0.0), 1016.0, 860.0 + 30.0 * under), 90.0)
            };
            c.save();
            c.translate((540.0, 630.0));
            c.scale((0.3 + 0.7 * k, 0.3 + 0.7 * k));
            c.translate((-540.0, -630.0));
            kit::bubble(c, &body, palette::CREAM, None);
            let small = kit::Say { size: 116.0, center: Point::new(540.0, 562.0), leading: 140.0, ink: palette::INK, mark: theme::alpha(palette::INK, 0.0), mark_ink: palette::INK, arrive: kit::Arrive::Rise };
            let a = kit::layout(ctx, &[&[("It's", 22.5), ("a", 22.75)]], &small);
            for (w, p) in &a {
                kit::word(c, ctx, t, w.0, p, &small, false, b(w.1), |_, mut g| {
                    g.dy -= 46.0 * spring::kick(boom, 2.4, 4.0).max(0.0);
                    g
                });
            }
            c.restore();
            let big = kit::Say { size: 176.0, center: Point::new(540.0, 736.0), ink: palette::TANGERINE, mark_ink: palette::TANGERINE, ..small };
            let m = kit::layout(ctx, &[&[("MARRIAGE.", 23.5)]], &big);
            let p = m[0].1;
            let drop = t - b(23.5);
            if drop > 0.0 {
                let f = ease::in_cubic(seg(t, b(23.5), slam));
                let squash = if boom >= 0.0 { 0.3 * spring::hit(boom, 3.2, 7.0) } else { 0.0 };
                c.save();
                c.translate((540.0, p.baseline));
                let s = 1.08 - 0.08 * f;
                c.scale((s * (1.0 + squash * 0.1), s * (1.0 - squash)));
                c.translate((-540.0, -p.baseline - 46.0 * (1.0 - f)));
                let line = ctx.fonts.black(p.size, "MARRIAGE.");
                line.draw_with(c, p.x, p.baseline + 10.0, &theme::fill(palette::INK), |g| letter(boom, g.i));
                line.draw_with(c, p.x, p.baseline, &theme::fill(palette::TANGERINE), |g| letter(boom, g.i));
                c.restore();
            }
        }

        let (mood, tag) = if married > 0.0 { (art::Mood::Shock, "MO, WITNESS") } else { (art::Mood::Sour, "MO, NOT A FAN") };
        let hop = 90.0 * spring::kick(boom, 1.5, 3.0).max(0.0);
        kit::speaker(c, ctx, t, Point::new(172.0, 1500.0 - hop), mood, start + 0.3, kit::talking(t, 17.0, 18.5).max(kit::talking(t, 22.5, 23.5)), tag, palette::BLUSH, palette::INK);
        kit::blanket(c, t, 0.5 + 0.5 * seg(age, 0.0, 0.42));
    }
    fn motion(&self, t: f32) -> f32 {
        let age = t - b(cues::HATER);
        let boom = t - b(23.5);
        if age < 0.45 { 56.0 } else if (0.0..0.55).contains(&boom) || t > b(cues::REWIND_B) { 40.0 } else if age < 1.4 { 30.0 } else { 9.0 }
    }
}

/// Letters of MARRIAGE ring outwards from the middle after it lands.
fn letter(boom: f32, i: usize) -> film::text::Gx {
    let d = boom - 0.03 * (i as f32 - 4.0).abs();
    film::text::Gx { dy: -42.0 * spring::kick(d, 2.6, 5.0), rot: (i as f32 - 4.0) * 2.4 * spring::kick(d, 2.0, 4.0), ..Default::default() }
}
