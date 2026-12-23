//! Beats 7-14. Close on the prey. A hand comes down, stops to say it is not hungry, creeps on,
//! and is caught.
use super::kit::{self, lin, oval, pt, soft};
use super::slice::{self, Slice};
use super::{dusk, hand, standoff, Scene};
use crate::{cues, palette};
use film::camera::Camera;
use film::engine::Ctx;
use film::text::Gx;
use film::theme::{alpha, fill, mix, stroke};
use film::time::{b, hash, seg};
use film::{ease, spring};
use skia_safe::{Canvas, Point, Rect};

pub struct Approach;

/// The floor of the box, seen close: cardboard running back into the dark.
fn floor(c: &Canvas) {
    c.draw_rect(Rect::new(-700.0, 700.0, 1800.0, 2500.0), &lin(pt(0.0, 700.0), pt(0.0, 1500.0), &[palette::CARD_DARK, palette::CARD, mix(palette::CARD, palette::CARD_DARK, 0.3)]));
    c.draw_rect(Rect::new(-700.0, 640.0, 1800.0, 704.0), &lin(pt(0.0, 640.0), pt(0.0, 704.0), &[mix(palette::CARD, palette::CREAM, 0.2), palette::CARD_DARK]));
    for (x, y, r) in [(190.0, 890.0, 110.0), (900.0, 1180.0, 160.0), (300.0, 1380.0, 90.0)] {
        oval(c, x, y, r, r * 0.45, &soft(alpha(palette::CARD_DARK, 0.5), 18.0));
    }
    for i in 0..44 {
        let h = |k: f32| hash(i as f32 * 4.4 + k);
        let (x, y) = (h(1.0) * 1300.0 - 110.0, 760.0 + h(2.0) * 740.0);
        let r = (5.0 + 13.0 * h(3.0)) * (0.6 + (y - 760.0) / 900.0);
        oval(c, x + 3.0, y + 5.0, r, r * 0.5, &fill(alpha(palette::INK, 0.22)));
        oval(c, x, y, r, r * 0.55, &fill(mix(palette::CRUST, palette::CHEESE_PALE, h(4.0))));
    }
    // flute lines of the cardboard
    for i in 0..5 {
        let y = 820.0 + (i * i) as f32 * 34.0;
        c.draw_line((-700.0, y), (1800.0, y + 30.0), &stroke(alpha(palette::CARD_DARK, 0.22), 6.0));
    }
}

/// Where the reaching hand's fingertips are.
fn reach(t: f32) -> (Point, f32) {
    let come = spring::Spring::settle(0.62, 0.9).act(t - b(cues::APPROACH) - 0.12, 0.05);
    let creep = ease::in_out_quart(seg(t, b(9.0), b(10.4)));
    let halt = spring::Spring::settle(0.36, 0.4).step(t - b(cues::FREEZE));
    let again = ease::in_out_quart(seg(t, b(12.0), b(13.3)));
    let bolt = ease::in_back(seg(t, b(cues::CAUGHT) - 0.06, b(cues::CAUGHT) + 0.16), 2.0);
    let x = 1420.0 - 640.0 * come - 70.0 * creep + 80.0 * halt - 120.0 * again + 900.0 * bolt;
    let y = -260.0 + 900.0 * come + 80.0 * creep - 90.0 * halt + 150.0 * again - 420.0 * bolt;
    (pt(x, y), 0.55 + 0.35 * come - 0.6 * halt + 0.5 * again)
}

pub fn world(c: &Canvas, t: f32, ctx: &Ctx) {
    let near = ease::smooth(seg(t, b(9.0), b(10.4)));
    let halt = spring::Spring::settle(0.6, 0.35).step(t - b(cues::FREEZE));
    let again = ease::smooth(seg(t, b(12.0), b(13.3)));
    let cam = Camera::at(560.0 + 30.0 * near - 40.0 * halt + 30.0 * again, 930.0 - 30.0 * halt, 0.98 + 0.06 * seg(t, b(cues::APPROACH), b(cues::STANDOFF)) + 0.07 * near + 0.11 * halt + 0.09 * again)
        .drift(t, 2.0, 1.9)
        .shaken(t, b(cues::FREEZE), 14.0);
    c.save();
    cam.layer(c, 0.4);
    kit::defocus(c, 9.0 + 7.0 * halt, |c| super::art::bokeh(c, t, 3.0, t - b(cues::FREEZE)));
    c.restore();
    c.save();
    cam.apply(c);
    floor(c);
    let (tip, open) = reach(t);
    // the hand's shadow lands on the slice before the hand does
    oval(c, tip.x - 40.0, 1010.0, 250.0, 100.0, &soft(alpha(palette::INK, 0.45 * seg(900.0 - tip.y, 500.0, 120.0)), 60.0));
    // the slice shakes harder the closer the fingers are
    let fear = (near * (1.0 - halt * 0.8) + again).min(1.0) * if t < b(cues::CAUGHT) { 1.0 } else { 0.0 };
    let slice = Slice { at: pt(505.0 + (t * 61.0).sin() * 5.0 * fear, 985.0), scale: 1.04, flat: 0.68, rot: -24.0 + 4.0 * spring::kick(t - b(cues::FREEZE), 2.2, 5.0), eyes: 0.9 + 0.2 * fear - 0.35 * spring::kick(t - b(11.75), 0.8, 2.0).max(0.0), look: if halt > 0.5 && again < 0.3 { (0.2, -0.3) } else { (0.85, -0.75) }, ..Default::default() };
    slice::draw(c, &slice);
    kit::steam(c, t, pt(430.0, 900.0), 1.2, t - b(cues::FREEZE), 0.16);
    let drum = if t > b(cues::FREEZE) && t < b(12.0) { t * 17.0 } else { t * 3.0 };
    hand::draw(c, hand::A, tip, 38.0, 1.16, open, drum, false);
    c.restore();
    kit::scrim(c, 1190.0, 1.0);
    words(c, t, ctx);
}

fn words(c: &Canvas, t: f32, ctx: &Ctx) {
    kit::kicker(c, ctx, t, "THE APPROACH", 1318.0, 222.0, 7.6, 13.2);
    let n = kit::Narr { x: kit::LEFT, y: 1416.0, size: 92.0, ink: palette::CREAM, until: 10.9 };
    kit::narrate(c, ctx, t, &[("He", 8.0), ("is", 8.4), ("not", 8.8)], &n, &kit::calm);
    let n = kit::Narr { y: 1534.0, size: 122.0, ink: palette::CHEESE, ..n };
    kit::narrate(c, ctx, t, &[("hungry.", 9.3)], &n, &|_, i, age| {
        // the stomach says otherwise: a swell rolls through the word
        let swell = spring::kick(age - 0.1 - 0.05 * i as f32, 1.5, 3.2).max(0.0);
        Gx { sx: 1.0 + 0.08 * swell, sy: 1.0 + 0.42 * swell, dy: -20.0 * swell, ..Default::default() }
    });
    let n = kit::Narr { x: kit::LEFT, y: 1470.0, size: 138.0, ink: palette::CREAM, until: 13.2 };
    kit::narrate(c, ctx, t, &[("He", 11.25), ("says.", 11.75)], &n, &|w, _, age| {
        // "says." leans back, looking the other way
        let lean = if w == 1 { spring::Spring::settle(0.5, 0.5).step(age - 0.16) } else { 0.0 };
        Gx { rot: 9.0 * lean, dx: 16.0 * lean, ..Default::default() }
    });
}

impl Scene for Approach {
    fn draw(&self, c: &Canvas, t: f32, ctx: &Ctx) {
        // caught: the camera whips after the hand into the next shot
        let whip = ease::in_out_quart(seg(t, b(cues::CAUGHT) + 0.06, b(cues::STANDOFF)));
        c.save();
        c.translate((-1080.0 * whip, 0.0));
        c.clip_rect(Rect::from_wh(1080.0, 1920.0), None, false);
        world(c, t, ctx);
        c.restore();
        if whip > 0.0 {
            c.save();
            c.translate((1080.0 * (1.0 - whip), 0.0));
            c.clip_rect(Rect::from_wh(1080.0, 1920.0), None, false);
            standoff::world(c, t, ctx);
            c.restore();
        }
        dusk::shadow(c, 1.0 - seg(t, b(cues::APPROACH), b(cues::APPROACH) + 0.28));
    }
    fn motion(&self, t: f32) -> f32 {
        if t > b(cues::CAUGHT) { 56.0 } else if t < b(8.6) || (b(cues::FREEZE)..b(cues::FREEZE) + 0.15).contains(&t) { 34.0 } else { 6.0 }
    }
}
