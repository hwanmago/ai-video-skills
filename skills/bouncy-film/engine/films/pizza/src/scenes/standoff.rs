//! Beats 14-21. Seen from above: two hands, each insisting the other take it.
use super::kit::{self, lin, oval, pt, soft};
use super::slice::{self, Slice};
use super::{hand, Scene};
use crate::{cues, palette};
use film::camera::Camera;
use film::engine::Ctx;
use film::text::Gx;
use film::theme::{alpha, fill, mix, stroke};
use film::time::{b, hash, seg};
use film::{ease, fx, spring};
use skia_safe::{Canvas, Rect};

pub struct Standoff;

/// The box from straight above, with the party's clutter round it.
pub fn top_down(c: &Canvas, t: f32) {
    c.draw_rect(Rect::new(-900.0, -900.0, 2000.0, 2800.0), &lin(pt(0.0, -200.0), pt(1080.0, 2100.0), &[palette::TEAL, palette::NIGHT]));
    let tray = Rect::new(46.0, 468.0, 1034.0, 1452.0);
    c.draw_round_rect(tray.with_offset((0.0, 34.0)), 40.0, 40.0, &soft(alpha(palette::INK, 0.7), 34.0));
    c.draw_round_rect(tray, 40.0, 40.0, &lin(pt(1000.0, 480.0), pt(80.0, 1440.0), &[mix(palette::CARD, palette::CREAM, 0.18), palette::CARD, mix(palette::CARD, palette::CARD_DARK, 0.55)]));
    c.draw_round_rect(tray.with_inset((26.0, 26.0)), 24.0, 24.0, &stroke(alpha(palette::CARD_DARK, 0.7), 8.0));
    // where the other slices were
    for i in 0..7 {
        let a = i as f32 * 0.897 + 0.4;
        let at = (540.0 + a.cos() * 270.0, 960.0 + a.sin() * 280.0);
        oval(c, at.0, at.1, 96.0 + 30.0 * hash(i as f32), 74.0, &soft(alpha(palette::CARD_DARK, 0.3), 22.0));
    }
    for i in 0..60 {
        let h = |k: f32| hash(i as f32 * 6.1 + k);
        let (x, y) = (100.0 + h(1.0) * 880.0, 520.0 + h(2.0) * 880.0);
        oval(c, x + 2.0, y + 4.0, 5.0 + 9.0 * h(3.0), 4.0 + 6.0 * h(4.0), &fill(alpha(palette::INK, 0.2)));
        oval(c, x, y, 5.0 + 9.0 * h(3.0), 4.0 + 6.0 * h(4.0), &fill(mix(palette::CRUST, palette::CHEESE_PALE, h(5.0))));
    }
    slice::olive(c, 196.0, 640.0, 30.0);
    // two cups and a napkin
    for (x, y, r, drink) in [(964.0, 330.0, 118.0, palette::TOMATO_DARK), (90.0, 1620.0, 136.0, palette::TEAL_LIGHT)] {
        oval(c, x - 18.0, y + 30.0, r, r, &soft(alpha(palette::INK, 0.55), 24.0));
        c.draw_circle((x, y), r, &fill(palette::CREAM));
        c.draw_circle((x, y), r - 16.0, &fill(mix(drink, palette::INK, 0.2)));
        for i in 0..6 {
            let a = t * 0.8 + i as f32;
            c.draw_circle((x + a.cos() * r * 0.5, y + (a * 1.3).sin() * r * 0.5), 5.0 + (i % 3) as f32 * 2.0, &fill(alpha(palette::CREAM, 0.55)));
        }
    }
    c.save();
    c.translate((950.0, 1650.0));
    c.rotate(18.0, None);
    c.draw_round_rect(Rect::new(-150.0, -150.0, 150.0, 150.0), 12.0, 12.0, &fill(mix(palette::CREAM, palette::TEAL_LIGHT, 0.2)));
    c.draw_line((-150.0, -40.0), (150.0, -40.0), &stroke(alpha(palette::TEAL, 0.25), 7.0));
    c.restore();
    // the lamp
    kit::light(c, pt(1000.0, 300.0), 1100.0, palette::LAMP, 0.26 + 0.03 * (t * 7.0).sin());
}

/// Sideways position of the slice: pushed right, pushed back left, never taken.
pub fn slice_x(t: f32) -> f32 {
    let push = |at: f64, d: f32| {
        let u = t - b(at);
        // wind up against the push, then slide and settle
        -0.09 * d * (seg(u, -0.22, -0.04) - seg(u, -0.04, 0.06)).max(0.0) + d * spring::Spring::settle(0.52, 0.5).step(u)
    };
    540.0 + push(cues::PUSH_A, 170.0) + push(cues::PUSH_B, -310.0)
}

/// The slice and the strand that still ties it to where it lay.
pub fn prey(c: &Canvas, t: f32, eyes: f32, look: (f32, f32)) {
    let x = slice_x(t);
    let speed = (slice_x(t) - slice_x(t - 0.05)) / 0.05;
    let stretched = (x - 540.0).abs();
    if stretched > 4.0 {
        slice::strand(c, pt(540.0, 1100.0), pt(x, 1090.0), 46.0 - 0.1 * stretched, 60.0, 0.0);
        oval(c, 540.0, 1102.0, 36.0, 24.0, &fill(palette::CHEESE));
    }
    let slice = Slice { at: pt(x, 960.0), scale: 0.88, rot: (speed * 0.006).clamp(-9.0, 9.0), pull: 1.0 + (speed.abs() * 0.00012).min(0.14), eyes, look, ..Default::default() };
    slice::draw(c, &slice);
}

fn hands(c: &Canvas, t: f32) {
    let x = slice_x(t);
    let leave = ease::in_back(seg(t, b(cues::LET_GO), b(cues::LET_GO) + 0.3), 2.2);
    // each arrives on its own, the left one a little first
    let l_in = spring::Spring::settle(0.6, 0.55).act(t - b(cues::STANDOFF) + 0.08, 0.04);
    let r_in = spring::Spring::settle(0.7, 0.65).step(t - b(14.35));
    let flinch = |at: f64| spring::kick(t - b(at) - 0.05, 1.7, 4.0);
    // left comes from below, right from above, so both sleeves stay in the picture
    let away_l = 620.0 * (1.0 - l_in) + 80.0 * flinch(cues::PUSH_B).max(0.0) + 900.0 * leave;
    let left = pt(x - 168.0 - 0.82 * away_l, 976.0 + 0.57 * away_l);
    let away_r = 620.0 * (1.0 - r_in) + 90.0 * flinch(cues::PUSH_A).max(0.0) + 900.0 * leave;
    let right = pt(x + 168.0 + 0.82 * away_r, 912.0 - 0.57 * away_r);
    hand::draw(c, hand::A, left, -122.0, 0.7, 0.35 + 0.3 * flinch(cues::PUSH_B).abs(), t * 4.0, true);
    hand::draw(c, hand::B, right, 58.0, 0.7, 0.35 + 0.3 * flinch(cues::PUSH_A).abs(), t * 3.3 + 2.0, false);
}

/// The camera: square above the box, then it leans into the slice as the hands let go.
pub fn camera(t: f32) -> Camera {
    let rack = ease::in_out_quart(seg(t, b(cues::LET_GO) + 0.04, b(cues::PAUSE) + 0.1));
    let lean = |at: f64| spring::Spring::settle(0.75, 0.7).step(t - b(at));
    let x = 540.0 + 50.0 * lean(cues::PUSH_A) - 80.0 * lean(cues::PUSH_B);
    let focus = slice_x(t);
    let still = 1.0 - seg(t, b(cues::LET_GO), b(cues::PAUSE));
    let mut cam = Camera::at(x + (focus - x) * rack, 960.0 - 40.0 * rack, 0.98 + 0.11 * seg(t, b(cues::STANDOFF), b(cues::LET_GO)) + 0.95 * rack)
        .drift(t, 3.0, 2.0 * still)
        .shaken(t, b(cues::PUSH_A), 16.0)
        .shaken(t, b(cues::PUSH_B), 28.0);
    cam.rot += -2.4 * lean(cues::PUSH_A) * (1.0 - rack) + 4.2 * lean(cues::PUSH_B) * (1.0 - rack);
    cam
}

pub fn world(c: &Canvas, t: f32, ctx: &Ctx) {
    let cam = camera(t);
    c.save();
    cam.apply(c);
    kit::defocus(c, 15.0 * ease::smooth(seg(t, b(cues::LET_GO), b(cues::PAUSE))), |c| top_down(c, t));
    let toward = if t > b(cues::PUSH_B) { -1.0 } else if t > b(cues::PUSH_A) { 1.0 } else { -0.6 };
    prey(c, t, 1.0, (toward, 0.1));
    hands(c, t);
    for (at, side) in [(cues::PUSH_A, -1.0), (cues::PUSH_B, 1.0)] {
        fx::confetti(c, pt(slice_x(t) + side * 230.0, 960.0), t - b(at), 9, 520.0);
    }
    c.restore();
    // the answer needs a darker ground than cardboard
    kit::scrim(c, 1150.0, 0.85 * seg(t, b(16.7), b(17.1)) * (1.0 - seg(t, b(cues::LET_GO), b(cues::LET_GO) + 0.25)));
    words(c, t, ctx);
}

fn words(c: &Canvas, t: f32, ctx: &Ctx) {
    // each line shoves in from its owner's side; the answer is louder
    let from = |side: f32, age: f32| side * 90.0 * (1.0 - spring::Spring::settle(0.4, 0.45).step(age));
    let n = kit::Narr { x: kit::LEFT, y: 352.0, size: 104.0, ink: palette::CREAM, until: cues::PUSH_B - 0.15 };
    let a = |w: usize, _: usize, age: f32| Gx { dx: from(-1.0, age) + if w == 1 { -0.3 } else { 0.0 }, ..Default::default() };
    if t < b(cues::LET_GO) {
        kit::narrate(c, ctx, t, &[("No,", 14.5), ("you", 14.9)], &n, &a);
        kit::narrate(c, ctx, t, &[("have", 15.3), ("it.", 15.7)], &kit::Narr { y: 458.0, ..n }, &a);
    }
    let width = |words: [&str; 2], size: f32| ctx.fonts.black(size, words[0]).width + ctx.fonts.black(size, words[1]).width + size * 0.26;
    let n = kit::Narr { x: 976.0 - width(["No,", "YOU"], 126.0), y: 1388.0, size: 126.0, ink: palette::CREAM, until: cues::LET_GO + 0.25 };
    let grow = spring::Spring::settle(0.3, 0.6).step(t - b(17.4) - 0.12);
    kit::narrate(c, ctx, t, &[("No,", 17.0), ("YOU", 17.4)], &n, &|w, i, age| {
        let mut g = Gx { dx: from(1.0, age), ..Default::default() };
        if w == 1 {
            // YOU swells past its neighbours and stays proud
            g.sx = 1.0 + 0.1 * grow;
            g.sy = 1.0 + 0.16 * grow;
            g.dx += (i as f32) * 8.0 * grow;
            g.dy -= 10.0 * grow;
        } else {
            g.dx -= 26.0 * grow;
        }
        g
    });
    // the proud word in cheese, painted over its cream self
    if (b(17.4)..b(cues::LET_GO + 0.25)).contains(&t) {
        let x = n.x + ctx.fonts.black(126.0, "No,").width + 126.0 * 0.26;
        let n = kit::Narr { x, ink: palette::CHEESE, ..n };
        kit::narrate(c, ctx, t, &[("YOU", 17.4)], &n, &|_, i, age| Gx { dx: from(1.0, age) + (i as f32) * 8.0 * grow, sx: 1.0 + 0.1 * grow, sy: 1.0 + 0.16 * grow, dy: -10.0 * grow, ..Default::default() });
    }
    let n = kit::Narr { x: 976.0 - width(["have", "it."], 126.0), y: 1516.0, size: 126.0, ink: palette::CREAM, until: cues::LET_GO + 0.3 };
    kit::narrate(c, ctx, t, &[("have", 17.9), ("it.", 18.2)], &n, &|_, _, age| Gx { dx: from(1.0, age), ..Default::default() });
}

impl Scene for Standoff {
    fn draw(&self, c: &Canvas, t: f32, ctx: &Ctx) { world(c, t, ctx); }
    fn motion(&self, t: f32) -> f32 {
        let near = |at: f64| (b(at)..b(at) + 0.22).contains(&t);
        if near(cues::PUSH_A) || near(cues::PUSH_B) || near(cues::LET_GO) { 44.0 } else if t > b(cues::LET_GO) { 20.0 } else { 5.0 }
    }
}
