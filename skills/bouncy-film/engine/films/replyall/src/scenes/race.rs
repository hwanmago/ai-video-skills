//! Beats 14-18. The mail leaves; the camera whips after it and backs off until the whole
//! office is in view, one desk for every copy. Then the desks answer, at the lens.
use super::art::{self, lerp};
use super::desk::{self, REPLY_ALL};
use super::{click, Scene};
use crate::{cues, palette as p};
use film::camera::Camera;
use film::engine::Ctx;
use film::theme::{alpha, fill, mix, stroke};
use film::time::{b, hash, seg};
use film::{ease, fx, spring};
use skia_safe::{Canvas, PathBuilder, Point, Rect};

pub struct Race;

const SX: f32 = 900.0;
const SY: f32 = 640.0;

/// Desk centres of the other 411, the near part of them.
fn desks() -> impl Iterator<Item = (usize, Point)> {
    (-6..8i32).flat_map(|row| (-4..13i32).map(move |col| (col, row))).filter_map(|(col, row)| {
        let at = Point::new(col as f32 * SX + if row % 2 == 0 { 0.0 } else { SX * 0.5 }, row as f32 * SY + 420.0);
        let mine = at.x > -620.0 && at.x < 2500.0 && at.y > -420.0 && at.y < 1480.0;
        (!mine).then_some((((row + 6) * 17 + col + 4) as usize, at))
    })
}

/// When the copy reaches the desk at `at`: further desks later.
fn arrives(i: usize, at: Point) -> f32 {
    let far = ((at.x - 1100.0).powi(2) + (at.y - 700.0).powi(2)).sqrt();
    b(cues::RACE + 1.1) + far / 6200.0 + 0.1 * hash(i as f32 * 3.7)
}

fn camera(t: f32) -> Camera {
    let from = click::camera(b(cues::RACE));
    let whip = ease::in_out_quart(seg(t, b(cues::RACE), b(cues::RACE + 1.2)));
    let out = ease::in_out_quart(seg(t, b(cues::RACE + 0.35), b(cues::RACE + 2.4)));
    let drift = ease::smooth(seg(t, b(cues::RACE + 2.0), b(cues::LETTERS)));
    let mut cam = Camera::at(
        lerp(lerp(from.x, 2900.0, whip), 2700.0, out) + 500.0 * drift,
        lerp(from.y, 420.0, out),
        // zoom moves evenly by ratio, not by difference
        from.zoom * (0.235 / from.zoom).powf(out) * (1.0 - 0.12 * drift),
    );
    cam.rot = -3.0 * (std::f32::consts::PI * whip).sin() + 1.2 * drift;
    cam
}

/// A desk, its screen and the head that comes up over it when the mail lands.
fn cubicle(c: &Canvas, t: f32, i: usize, at: Point) {
    let age = t - arrives(i, at);
    let h = |k: f32| hash(i as f32 * 9.1 + k);
    c.save();
    c.translate((at.x, at.y));
    let wall = if age >= 0.0 { mix(p::PEACH, p::LILAC_PALE, ease::smooth(age / 0.7)) } else { p::LILAC_PALE };
    art::card(c, Rect::new(-330.0, -230.0, 330.0, 150.0), 70.0, wall, 12.0, 0.0);
    // the neighbour: a head that pops up like a meerkat
    let up = spring::Spring::settle(0.32, 0.45).step(age - 0.05);
    let skin = [p::PEACH, p::BUTTER, p::MINT, p::VIOLET][(h(1.0) * 3.99) as usize];
    let head = Point::new(120.0, 40.0 - 170.0 * up);
    art::card(c, Rect::new(head.x - 70.0, head.y + 50.0, head.x + 70.0, 130.0), 56.0, mix(skin, p::PLUM, 0.4), 11.0, 0.0);
    c.draw_circle(head, 78.0, &fill(skin));
    c.draw_circle(head, 78.0, &stroke(p::INK, 12.0));
    for x in [-28.0f32, 28.0] {
        if age >= 0.0 {
            c.draw_circle((head.x + x, head.y - 8.0), 20.0, &fill(p::WHITE));
            c.draw_circle((head.x + x, head.y - 8.0), 20.0, &stroke(p::INK, 8.0));
            c.draw_circle((head.x + x, head.y - 8.0), 7.0, &fill(p::INK));
        } else {
            c.draw_line((head.x + x - 14.0, head.y - 8.0), (head.x + x + 14.0, head.y - 8.0), &stroke(p::INK, 9.0));
        }
    }
    if age >= 0.0 { c.draw_circle((head.x, head.y + 34.0), 13.0, &fill(p::INK)); }
    art::card(c, Rect::new(-240.0, -130.0, 10.0, 60.0), 24.0, p::PLUM, 12.0, 0.0);
    c.draw_round_rect(Rect::new(-216.0, -108.0, -14.0, 36.0), 10.0, 10.0, &fill(if age >= 0.0 { p::WHITE } else { p::MINT }));
    art::card(c, Rect::new(-300.0, 96.0, 300.0, 156.0), 24.0, mix(p::PEACH, p::PAPER, 0.3), 12.0, 0.0);
    if age >= 0.0 {
        let k = spring::Spring::settle(0.4, 0.35).step(age);
        c.save();
        c.translate((-115.0, -36.0));
        c.scale((k, k));
        c.rotate((h(2.0) - 0.5) * 30.0, None);
        art::envelope(c, 170.0, 0.0, 0.0, p::PAPER);
        c.restore();
        fx::burst(c, Point::new(-115.0, -36.0), 110.0 + 90.0 * ease::out_cubic(age / 0.4), 140.0 + 110.0 * ease::out_cubic(age / 0.4), 8, h(3.0), alpha(p::CORAL, 1.0 - age / 0.45), 18.0);
    }
    c.restore();
}

/// The one mail itself: it pops out of the button, draws back and shoots off.
fn hero(c: &Canvas, t: f32) {
    let age = t - b(cues::RACE);
    let go = seg(t, b(cues::RACE + 0.2), b(cues::RACE + 0.95));
    if age < 0.0 || go >= 1.0 { return; }
    let pop = spring::Spring::settle(0.4, 0.3).step(age);
    let k = ease::in_back(go, 2.2);
    c.save();
    c.translate((REPLY_ALL.center_x() + 1500.0 * k, REPLY_ALL.center_y() - 130.0 * pop - 260.0 * k.max(0.0)));
    c.rotate(-12.0 * pop - 10.0 * k, None);
    c.scale((pop, pop));
    art::envelope(c, 250.0, 16.0 * (t * 24.0).sin(), 0.0, p::PAPER);
    c.restore();
}

/// A copy on its way, arcing from our screen to a desk.
fn flight(c: &Canvas, t: f32, i: usize, to: Point) {
    let land = arrives(i, to);
    let start = b(cues::RACE + 0.55) + 0.12 * hash(i as f32);
    let k = ease::in_out_quart(seg(t, start, land));
    if t <= start || t >= land { return; }
    let from = Point::new(REPLY_ALL.center_x(), REPLY_ALL.center_y());
    let at = |k: f32| Point::new(lerp(from.x, to.x - 115.0, k), lerp(from.y, to.y - 36.0, k) - 620.0 * k * (1.0 - k) * 2.0);
    for n in 1..5 {
        let q = at((k - 0.035 * n as f32).max(0.0));
        c.draw_circle(q, 26.0 - 4.5 * n as f32, &fill(alpha(p::WHITE, 0.75 - 0.15 * n as f32)));
    }
    let (now, next) = (at(k), at((k + 0.02).min(1.0)));
    c.save();
    c.translate((now.x, now.y));
    c.rotate((next.y - now.y).atan2(next.x - now.x).to_degrees() * 0.6, None);
    art::envelope(c, 190.0, 14.0 * (t * 24.0 + i as f32).sin(), 0.0, p::PAPER);
    c.restore();
}

impl Scene for Race {
    fn draw(&self, c: &Canvas, t: f32, ctx: &Ctx) {
        let cam = camera(t);
        desk::wall(c, t, p::LILAC, None);
        c.save();
        cam.apply(c);
        // the office floor, with aisles that show how fast we are going
        for row in -7..9 {
            let y = row as f32 * SY + 200.0 + 420.0;
            c.draw_rect(Rect::new(-6000.0, y, 14000.0, y + 90.0), &fill(alpha(p::VIOLET, 0.22)));
        }
        for (i, at) in desks() { cubicle(c, t, i, at); }
        c.restore();
        // our own desk stays where we left it
        let mut screen = click::screen(b(cues::RACE));
        screen.press = (0.0, 0.0);
        desk::room(c, ctx, &cam, t, t - b(cues::RACE), &screen);
        c.save();
        cam.apply(c);
        let (at, _) = click::pointer(b(cues::RACE));
        // flung back by the launch
        let fling = t - b(cues::RACE);
        let away = ease::smooth(seg(t, b(cues::RACE + 0.6), b(cues::RACE + 1.6)));
        art::cursor(c, t, Point::new(at.x - 150.0 * ease::out_cubic(fling / 0.3), at.y + 40.0 * ease::out_cubic(fling / 0.3)), 0.62 + 0.9 * away, -4.0 - 24.0 * spring::Spring::settle(0.3, 0.8).step(fling), 0.0, art::Mood::Wide);
        for (i, to) in desks() { flight(c, t, i, to); }
        hero(c, t);
        c.restore();
        // the count of those who got it
        // counted in whole frames, so the motion blur never doubles a digit
        let shown = (t * 60.0 + 0.01).floor() / 60.0;
        let n = 1.0 + 411.0 * ease::in_out_quart(seg(shown, b(cues::RACE + 0.5), b(cues::RACE + 2.6)));
        let pop = spring::Spring::settle(0.44, 0.45).step(t - b(cues::RACE + 0.5));
        let done = t - b(cues::RACE + 2.6);
        let bump = 1.0 + 0.16 * spring::hit(done, 3.0, 7.0) * if done >= 0.0 { 1.0 } else { 0.0 };
        art::pill(c, ctx, Point::new(960.0, 140.0), 100.0, &if n < 1.5 { "1 inbox".to_string() } else { format!("{} inboxes", n.round() as u32) }, p::CORAL, p::WHITE, pop * bump, 0.0);
        // every desk writes back, straight at us
        for i in 0..46 {
            let h = |k: f32| hash(i as f32 * 5.9 + k);
            let go = b(cues::LETTERS - 1.1) + 0.3 * h(1.0);
            let k = ease::in_cubic(seg(t, go, go + 0.34));
            if t <= go || k >= 1.0 { continue; }
            let from = Point::new(960.0 + (h(2.0) - 0.5) * 1700.0, 540.0 + (h(3.0) - 0.5) * 900.0);
            c.save();
            c.translate((from.x + (from.x - 960.0) * 1.4 * k, from.y + (from.y - 540.0) * 1.4 * k));
            c.rotate((h(4.0) - 0.5) * 80.0 * (1.0 + k), None);
            art::envelope(c, 50.0 + 800.0 * k, 0.0, 0.0, if i % 4 == 0 { p::PEACH } else { p::PAPER });
            c.restore();
        }
        // and one of them fills the lens
        let k = ease::in_cubic(seg(t, b(cues::LETTERS - 0.75), b(cues::LETTERS)));
        if k > 0.0 {
            c.save();
            c.translate((960.0, lerp(380.0, 560.0, k)));
            c.rotate(-14.0 * (1.0 - k), None);
            art::envelope(c, 60.0 + 2500.0 * k, 0.0, 0.0, p::PAPER);
            c.restore();
        }
        // the whip itself: streaks
        let streak = (std::f32::consts::PI * seg(t, b(cues::RACE), b(cues::RACE + 1.1))).sin();
        if streak > 0.05 {
            let mut path = PathBuilder::new();
            for i in 0..16 {
                let y = 40.0 + 68.0 * i as f32;
                let x = 2400.0 - ((t * 5200.0 + hash(i as f32) * 2600.0) % 2900.0);
                path.move_to((x, y));
                path.line_to((x + 120.0 + 260.0 * streak, y));
            }
            c.draw_path(&path.detach(), &stroke(alpha(p::WHITE, 0.8 * streak), 9.0));
        }
    }
    fn motion(&self, t: f32) -> f32 {
        if t < b(cues::RACE + 2.4) || t > b(cues::LETTERS - 1.1) { 48.0 } else { 12.0 }
    }
}
