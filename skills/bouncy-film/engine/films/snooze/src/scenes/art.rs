//! Drawings made only of shapes: the alarm clock, the bedroom, and Mo the microphone.
use crate::palette;
use film::theme::{alpha, fill, mix, stroke};
use film::{ease, fx, spring, time};
use skia_safe::{Canvas, Color, PathBuilder, Point, RRect, Rect};

const LINE: f32 = 8.0;

/// Fill then ink outline, the look of every object.
fn inked(c: &Canvas, path: &skia_safe::Path, color: Color) {
    c.draw_path(path, &fill(color));
    c.draw_path(path, &stroke(palette::INK, LINE));
}
fn inked_round(c: &Canvas, r: Rect, radius: f32, color: Color) {
    let rr = RRect::new_rect_xy(r, radius, radius);
    c.draw_rrect(rr, &fill(color));
    c.draw_rrect(rr, &stroke(palette::INK, LINE));
}
fn inked_circle(c: &Canvas, at: impl Into<Point> + Copy, r: f32, color: Color) {
    c.draw_circle(at, r, &fill(color));
    c.draw_circle(at, r, &stroke(palette::INK, LINE));
}

/// Twin-bell alarm clock. `ring` 0..1 shakes it, `press` 0..1 sinks the snooze button,
/// `minutes` is the time after 7:00.
pub fn clock(c: &Canvas, at: Point, r: f32, t: f32, ring: f32, press: f32, minutes: f32) {
    c.save();
    c.translate((at.x, at.y + r));
    c.rotate((t * 62.0).sin() * 9.0 * ring, None);
    c.translate((0.0, -r + (t * 90.0).sin().abs() * -r * 0.05 * ring));
    // legs
    for s in [-1.0f32, 1.0] {
        c.draw_line((s * r * 0.55, r * 0.75), (s * r * 0.82, r * 1.12), &stroke(palette::INK, r * 0.16));
    }
    // bells
    for s in [-1.0f32, 1.0] {
        c.save();
        c.translate((s * r * 0.66, -r * 0.80));
        c.rotate(s * 38.0, None);
        let mut b = PathBuilder::new();
        b.move_to((-r * 0.42, r * 0.06));
        b.cubic_to((-r * 0.42, -r * 0.46), (r * 0.42, -r * 0.46), (r * 0.42, r * 0.06));
        b.close();
        inked(c, &b.detach(), palette::BUTTER);
        c.restore();
    }
    // snooze button
    let y = -r * (1.22 - 0.16 * press);
    c.draw_line((0.0, y), (0.0, -r * 0.9), &stroke(palette::INK, r * 0.12));
    inked_round(c, Rect::from_xywh(-r * 0.36, y - r * 0.16, r * 0.72, r * 0.26), r * 0.13, palette::TANGERINE);
    inked_circle(c, (0.0, 0.0), r, palette::TANGERINE);
    inked_circle(c, (0.0, 0.0), r * 0.78, palette::CREAM);
    for i in 0..12 {
        let a = i as f32 / 12.0 * std::f32::consts::TAU;
        let k = if i % 3 == 0 { 0.58 } else { 0.66 };
        c.draw_line((a.sin() * r * k, -a.cos() * r * k), (a.sin() * r * 0.70, -a.cos() * r * 0.70), &stroke(palette::INK, r * 0.035));
    }
    let hand = |angle: f32, len: f32, w: f32| c.draw_line((0.0, 0.0), (angle.sin() * len, -angle.cos() * len), &stroke(palette::INK, w));
    hand((7.0 + minutes / 60.0) / 12.0 * std::f32::consts::TAU, r * 0.38, r * 0.09);
    hand(minutes / 60.0 * std::f32::consts::TAU, r * 0.56, r * 0.065);
    c.draw_circle((0.0, 0.0), r * 0.075, &fill(palette::TANGERINE));
    c.restore();
    if ring > 0.05 {
        let flick = ((t * 14.0).floor() as i32 % 2) as f32 * 0.12;
        for (from, to) in [(-2.75f32, -2.15f32), (-0.99, -0.39)] {
            for i in 0..3 {
                let a = from + (to - from) * i as f32 / 2.0 + flick;
                let p = |k: f32| (at.x + a.cos() * r * k, at.y + a.sin() * r * k);
                c.draw_line(p(1.42), p(1.42 + 0.34 * ring), &stroke(palette::INK, r * 0.075));
            }
        }
    }
}

/// The same moment, told three times. `u` is seconds since the replay began: the alarm
/// rings, an arm comes out and slaps it at `u = SLAP`, then the sleeper sinks back.
pub const SLAP: f32 = 0.55;

/// The room inside a 952 x 620 card (local coordinates).
pub fn bedroom(c: &Canvas, t: f32, u: f32, minutes: f32) {
    let skin = palette::BLUSH;
    // wall, floor, window with a rising sun
    c.draw_rect(Rect::from_xywh(-900.0, -900.0, 2760.0, 1460.0), &fill(mix(palette::MINT, palette::CREAM, 0.25)));
    // wallpaper dots, so a camera move shows on the wall
    for i in 0..48 {
        let (col, row) = (i % 8, i / 8);
        let at = (-500.0 + col as f32 * 280.0 + (row % 2) as f32 * 140.0, -640.0 + row as f32 * 230.0);
        c.draw_circle(at, 13.0, &fill(alpha(palette::PINE, 0.10)));
    }
    c.draw_rect(Rect::from_xywh(-900.0, 540.0, 2760.0, 900.0), &fill(mix(palette::BUTTER, palette::PLUM, 0.35)));
    c.draw_line((-900.0, 540.0), (1860.0, 540.0), &stroke(palette::INK, LINE));
    let win = Rect::from_xywh(330.0, 70.0, 230.0, 210.0);
    c.save();
    c.clip_rrect(RRect::new_rect_xy(win, 24.0, 24.0), None, true);
    c.draw_rect(win, &fill(palette::BUTTER));
    // the sun climbs as the morning is slept away
    let climb = 120.0 * (minutes / 287.0).clamp(0.0, 1.0);
    fx::burst(c, Point::new(445.0, 280.0 - climb), 85.0, 190.0, 14, t * 0.25, palette::CREAM, 14.0);
    inked_circle(c, (445.0, 280.0 - climb), 66.0, palette::TANGERINE);
    c.restore();
    c.draw_rrect(RRect::new_rect_xy(win, 24.0, 24.0), &stroke(palette::INK, LINE));
    // curtains breathing in the morning air; the hem moves after the top
    for side in [-1.0f32, 1.0] {
        let x = 445.0 + side * 150.0;
        let sway = (t * 2.1 + side).sin() * 16.0;
        let hem = (t * 2.1 + side - 0.7).sin() * 30.0;
        let mut p = PathBuilder::new();
        p.move_to((x - 40.0, 40.0));
        p.line_to((x + 40.0, 40.0));
        p.cubic_to((x + 30.0 + sway, 140.0), (x + 56.0 + hem, 220.0), (x + 40.0 + hem, 320.0));
        p.quad_to((x + hem, 290.0), (x - 40.0 + hem, 318.0));
        p.cubic_to((x - 24.0 + hem, 220.0), (x - 50.0 + sway, 130.0), (x - 40.0, 40.0));
        p.close();
        inked(c, &p.detach(), palette::BLUSH);
    }
    // dust in the light
    for i in 0..10 {
        let h = |k: f32| time::hash(i as f32 * 5.3 + k);
        let x = 130.0 + h(1.0) * 720.0 + (t * 0.8 + h(2.0) * 6.0).sin() * 24.0;
        let y = (h(3.0) * 500.0 - t * (14.0 + 22.0 * h(4.0))).rem_euclid(500.0);
        c.draw_circle((x, y), 4.0 + 4.0 * h(5.0), &fill(alpha(palette::CREAM, 0.9)));
    }
    // nightstand
    inked_round(c, Rect::from_xywh(690.0, 410.0, 200.0, 132.0), 20.0, palette::TANGERINE);
    c.draw_line((760.0, 474.0), (820.0, 474.0), &stroke(palette::INK, 12.0));
    // headboard, mattress
    inked_round(c, Rect::from_xywh(40.0, 220.0, 80.0, 340.0), 36.0, palette::PINE);
    inked_round(c, Rect::from_xywh(90.0, 430.0, 530.0, 90.0), 30.0, palette::CREAM);
    c.draw_line((590.0, 522.0), (590.0, 556.0), &stroke(palette::INK, 16.0));

    // pillow and sleeper
    let sink = ease::smooth((u - SLAP - 0.15) / 0.5) * 14.0;
    let breathe = (t * 3.2).sin() * 8.0;
    inked_round(c, Rect::from_xywh(110.0, 352.0 + sink, 240.0, 92.0 - sink * 0.5), 46.0, palette::CREAM);
    let head = Point::new(236.0, 344.0 + sink * 1.4 + breathe * 0.4);
    inked_circle(c, head, 72.0, skin);
    let mut hair = PathBuilder::new();
    hair.move_to((head.x - 70.0, head.y - 14.0));
    hair.cubic_to((head.x - 62.0, head.y - 112.0), (head.x + 50.0, head.y - 112.0), (head.x + 68.0, head.y - 30.0));
    hair.cubic_to((head.x + 20.0, head.y - 50.0), (head.x - 30.0, head.y - 46.0), (head.x - 70.0, head.y - 14.0));
    hair.close();
    inked(c, &hair.detach(), palette::PLUM);
    // nightcap: the tail and pompom swing after the head, later still after a slap
    let flick = spring::kick(u - SLAP - 0.06, 2.2, 3.5) * 60.0;
    let swing = (t * 3.2 - 0.9).sin() * 14.0 + flick;
    let tip = Point::new(head.x - 112.0 + swing, head.y - 34.0 + (t * 3.2 - 1.3).sin() * 10.0 - flick * 0.5);
    let mut cap = PathBuilder::new();
    cap.move_to((head.x - 58.0, head.y - 48.0));
    cap.cubic_to((head.x - 40.0, head.y - 130.0), (head.x + 20.0, head.y - 116.0), (head.x + 46.0, head.y - 66.0));
    cap.cubic_to((head.x - 6.0, head.y - 76.0), (head.x - 70.0, head.y - 96.0), tip);
    cap.quad_to((head.x - 92.0, head.y - 72.0), (head.x - 58.0, head.y - 48.0));
    cap.close();
    inked(c, &cap.detach(), palette::TANGERINE);
    let pom = Point::new(tip.x + (t * 3.2 - 2.0).sin() * 6.0 + flick * 0.35, tip.y + 10.0);
    inked_circle(c, pom, 22.0, palette::CREAM);
    // eyes shut, or one squinting open while the alarm rings
    for dx in [-24.0f32, 26.0] {
        c.draw_arc(Rect::from_xywh(head.x + dx - 15.0, head.y - 8.0, 30.0, 22.0), 20.0, 140.0, false, &stroke(palette::INK, 7.0));
    }
    c.draw_arc(Rect::from_xywh(head.x - 8.0, head.y + 24.0, 26.0, 16.0), 200.0, 140.0, false, &stroke(palette::INK, 6.0));

    // blanket
    let mut b = PathBuilder::new();
    b.move_to((268.0, 430.0));
    b.cubic_to((300.0, 366.0 + breathe), (380.0, 352.0 + breathe), (450.0, 372.0 + breathe));
    b.cubic_to((520.0, 392.0 + breathe), (600.0, 374.0 + breathe), (634.0, 440.0));
    b.line_to((634.0, 510.0));
    b.cubic_to((520.0, 540.0), (370.0, 540.0), (268.0, 505.0));
    b.close();
    inked(c, &b.detach(), palette::PINE);
    for x in [350.0f32, 450.0, 545.0] {
        c.draw_line((x, 418.0 + breathe * 0.5), (x - 26.0, 500.0), &stroke(alpha(palette::MINT, 0.5), 10.0));
    }

    // clock, ringing until the slap
    let ring = if u < SLAP { ease::out_cubic((u - 0.05) / 0.2) } else { 0.0 };
    let press = spring::hit(u - SLAP, 2.5, 6.0).max(0.0) * time::clamp01((u - SLAP) * 60.0);
    clock(c, Point::new(790.0, 302.0), 92.0, t, ring, press, minutes);

    // the arm: out to the button, down on it, back under the blanket
    let reach = if u < SLAP { ease::in_quad((u - SLAP + 0.3) / 0.3) } else { 1.0 - ease::smooth((u - SLAP - 1.0) / 0.35) };
    if reach > 0.01 {
        let from = Point::new(420.0, 392.0);
        let button = Point::new(786.0, 190.0 + press * 14.0);
        let hand = Point::new(from.x + (button.x - from.x) * reach, from.y + (button.y - from.y) * reach - (reach * std::f32::consts::PI).sin() * 110.0);
        let mut a = PathBuilder::new();
        a.move_to(from);
        a.quad_to((from.x + (hand.x - from.x) * 0.45, hand.y - 90.0 * reach), hand);
        let a = a.detach();
        c.draw_path(&a, &stroke(palette::INK, 52.0));
        c.draw_path(&a, &stroke(skin, 36.0));
        inked_circle(c, hand, 36.0, skin);
        // fingers keep drumming after the hand has arrived
        for i in 0..3 {
            let a = -1.9 + i as f32 * 0.55 + 0.2 * (t * 9.0 - i as f32 * 0.8).sin();
            let tip = (hand.x + a.cos() * 56.0, hand.y + a.sin() * 56.0);
            c.draw_line(hand, tip, &stroke(palette::INK, 24.0));
            c.draw_line(hand, tip, &stroke(skin, 13.0));
        }
    }
    if (SLAP..SLAP + 0.35).contains(&u) {
        let k = (u - SLAP) / 0.35;
        fx::burst(c, Point::new(790.0, 190.0), 60.0 + 50.0 * k, 100.0 + 90.0 * k, 9, 0.3, palette::INK, 10.0 * (1.0 - k));
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum Mood { Plain, Fan, Sour, Coach, Shock }

/// Mo, the narrator: a microphone with a face. He breathes, blinks, opens his mouth with
/// `talk`, squashes with `squash`, and his cable follows him late.
pub fn mo(c: &Canvas, at: Point, r: f32, mood: Mood, t: f32, talk: f32, squash: f32) {
    let k = r / 100.0;
    let breathe = (t * 3.4).sin() * 0.035;
    c.save();
    c.translate(at);
    c.scale((k, k));
    let lag = (t * 3.4 - 1.1).sin() * 34.0;
    let mut cord = PathBuilder::new();
    cord.move_to((0.0, 185.0));
    cord.cubic_to((lag * 0.4, 250.0), (-60.0 + lag, 250.0), (-90.0 + lag * 1.6, 330.0));
    c.draw_path(&cord.detach(), &stroke(palette::INK, 14.0));
    c.translate((0.0, 190.0));
    c.rotate((t * 2.2).sin() * 3.0, None);
    c.scale((1.0 + squash * 0.7 - breathe * 0.5, 1.0 - squash + breathe));
    c.translate((0.0, -190.0));
    // handle and collar
    let mut h = PathBuilder::new();
    h.move_to((-34.0, 70.0));
    h.line_to((34.0, 70.0));
    h.line_to((22.0, 190.0));
    h.line_to((-22.0, 190.0));
    h.close();
    inked(c, &h.detach(), palette::PLUM);
    inked_round(c, Rect::from_xywh(-52.0, 70.0, 104.0, 32.0), 16.0, palette::BUTTER);
    // head with a grille cap
    let body = RRect::new_rect_xy(Rect::from_xywh(-92.0, -112.0, 184.0, 196.0), 90.0, 90.0);
    c.draw_rrect(body, &fill(palette::CREAM));
    c.save();
    c.clip_rrect(body, None, true);
    c.draw_rect(Rect::from_xywh(-92.0, -112.0, 184.0, 66.0), &fill(mix(palette::CREAM, palette::PLUM, 0.22)));
    for i in -4..=4 {
        let x = i as f32 * 24.0;
        c.draw_line((x, -112.0), (x, -46.0), &stroke(alpha(palette::INK, 0.45), 5.0));
    }
    for y in [-90.0f32, -68.0] {
        c.draw_line((-92.0, y), (92.0, y), &stroke(alpha(palette::INK, 0.45), 5.0));
    }
    c.restore();
    c.draw_line((-91.0, -46.0), (91.0, -46.0), &stroke(palette::INK, LINE));
    c.draw_rrect(body, &stroke(palette::INK, LINE));
    let eye = |x: f32| Point::new(x, -6.0);
    let ink = palette::INK;
    let blink = (t + 0.4).rem_euclid(2.3) < 0.11;
    match mood {
        Mood::Fan => {
            for x in [-36.0, 36.0] { star(c, eye(x), 30.0, palette::TANGERINE); }
            let mut m = PathBuilder::new();
            m.move_to((-34.0, 32.0));
            m.cubic_to((-24.0, 82.0), (24.0, 82.0), (34.0, 32.0));
            m.close();
            inked(c, &m.detach(), palette::PLUM);
        }
        Mood::Sour => {
            for x in [-36.0f32, 36.0] {
                c.draw_line((x - 24.0, -12.0), (x + 24.0, -12.0), &stroke(ink, 10.0));
                c.draw_circle((x + 8.0, 1.0), 10.0, &fill(ink));
            }
            c.draw_line((-28.0, 46.0), (26.0, 40.0), &stroke(ink, 10.0));
        }
        Mood::Coach => {
            inked_round(c, Rect::from_xywh(-96.0, -56.0, 192.0, 26.0), 10.0, palette::TANGERINE);
            for x in [-36.0f32, 36.0] {
                c.draw_circle(eye(x), 12.0, &fill(ink));
                c.draw_line((x - 22.0, -30.0), (x + 22.0, -22.0 - x.signum() * -8.0), &stroke(ink, 9.0));
            }
            let mut m = PathBuilder::new();
            m.move_to((-30.0, 36.0));
            m.quad_to((0.0, 66.0), (30.0, 36.0));
            m.close();
            inked(c, &m.detach(), palette::CREAM);
        }
        Mood::Shock => {
            for x in [-36.0f32, 36.0] {
                inked_circle(c, eye(x), 25.0, palette::CREAM);
                c.draw_circle(eye(x), 7.0, &fill(ink));
            }
            c.draw_oval(Rect::from_xywh(-18.0, 30.0, 36.0, 46.0), &fill(ink));
        }
        Mood::Plain => {
            for x in [-36.0, 36.0] {
                if blink { c.draw_line((x - 13.0, -6.0), (x + 13.0, -6.0), &stroke(ink, 9.0)); } else { c.draw_circle(eye(x), 13.0, &fill(ink)); }
            }
            c.draw_arc(Rect::from_xywh(-26.0, 18.0, 52.0, 36.0), 20.0, 140.0, false, &stroke(ink, 10.0));
        }
    }
    if talk > 0.05 {
        c.draw_oval(Rect::from_xywh(-24.0, 36.0 - 10.0 * talk, 48.0, 12.0 + 36.0 * talk), &fill(ink));
    }
    for x in [-66.0f32, 66.0] {
        c.draw_oval(Rect::from_xywh(x - 16.0, 14.0, 32.0, 18.0), &fill(alpha(palette::BLUSH, 0.8)));
    }
    c.restore();
}

pub fn star(c: &Canvas, at: Point, r: f32, color: Color) {
    let mut b = PathBuilder::new();
    for i in 0..10 {
        let a = i as f32 / 10.0 * std::f32::consts::TAU - std::f32::consts::FRAC_PI_2;
        let rr = if i % 2 == 0 { r } else { r * 0.46 };
        let p = (at.x + a.cos() * rr, at.y + a.sin() * rr);
        if i == 0 { b.move_to(p); } else { b.line_to(p); }
    }
    b.close();
    let p = b.detach();
    c.draw_path(&p, &fill(color));
    c.draw_path(&p, &stroke(palette::INK, 6.0));
}

pub fn heart(c: &Canvas, at: Point, r: f32, color: Color) {
    let mut b = PathBuilder::new();
    b.move_to((at.x, at.y + r));
    b.cubic_to((at.x - r * 1.7, at.y - r * 0.2), (at.x - r * 0.7, at.y - r * 1.35), (at.x, at.y - r * 0.4));
    b.cubic_to((at.x + r * 0.7, at.y - r * 1.35), (at.x + r * 1.7, at.y - r * 0.2), (at.x, at.y + r));
    b.close();
    inked(c, &b.detach(), color);
}

/// A wedding ring with a stone.
pub fn ring(c: &Canvas, at: Point, r: f32) {
    c.draw_circle(at, r, &stroke(palette::INK, r * 0.46));
    c.draw_circle(at, r, &stroke(palette::BUTTER, r * 0.24));
    let mut b = PathBuilder::new();
    let top = at.y - r * 1.1;
    b.move_to((at.x - r * 0.45, top - r * 0.2));
    b.line_to((at.x - r * 0.22, top - r * 0.55));
    b.line_to((at.x + r * 0.22, top - r * 0.55));
    b.line_to((at.x + r * 0.45, top - r * 0.2));
    b.line_to((at.x, top + r * 0.32));
    b.close();
    inked(c, &b.detach(), palette::MINT);
}
