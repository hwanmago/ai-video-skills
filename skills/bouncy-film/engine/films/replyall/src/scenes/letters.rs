//! Beats 18-26. Two replies, read in full: a polite plea, then a bellow that does the very
//! thing it forbids. Both go to everyone, and the heap rises behind them.
use super::art::{self, lerp};
use super::Scene;
use crate::{cues, palette as p};
use film::camera::Camera;
use film::engine::Ctx;
use film::theme::{alpha, fill, mix, stroke};
use film::time::{b, hash, seg};
use film::words::{self, Arrive, Say};
use film::{ease, fx, spring};
use skia_safe::{Canvas, Point, Rect};

pub struct Letters;

/// "STOP" lands this long after its beat.
const FALL: f32 = 0.14;

fn camera(t: f32) -> Camera {
    let (stop, all) = (b(cues::STOP) + FALL, b(cues::ALL));
    let near = ease::smooth(seg(t, b(cues::REMOVE), b(cues::STOP)));
    let back = spring::Spring::settle(0.55, 0.7).step(t - b(cues::STOP));
    let lean = ease::smooth(seg(t, b(cues::ALL + 0.5), b(cues::WAVE)));
    let zoom = lerp(lerp(1.0, 1.07, near), 0.98, back) * (1.0 + 0.06 * lean) * (1.0 + 0.05 * spring::hit(t - all, 2.4, 8.0) * if t >= all { 1.0 } else { 0.0 });
    let mut cam = Camera::at(960.0 - 26.0 * near + 26.0 * back, 540.0 - 24.0 * near + 24.0 * back, zoom).drift(t, 2.0, 0.55);
    cam.rot += -1.8 * spring::kick(t - stop, 1.8, 3.5) + 1.0 * near * (1.0 - back);
    cam.shaken(t, stop, 46.0).shaken(t, all, 22.0).shaken(t, b(cues::STAMP_1), 9.0)
}

/// The rubber stamp both replies wear.
fn stamp(c: &Canvas, ctx: &Ctx, t: f32, at: Point, size: f32, when: f64, color: skia_safe::Color) {
    let age = t - b(when);
    // it comes down from above the page: big, then pressed
    let k = ease::in_cubic((age + 0.09) / 0.09);
    if age < -0.09 { return; }
    let scale = 1.0 + 1.4 * (1.0 - k) - 0.12 * spring::hit(age, 4.0, 10.0) * if age >= 0.0 { 1.0 } else { 0.0 };
    art::smack_marks(c, at, age, size * 3.4);
    art::pill(c, ctx, at, size, "Sent to everyone", color, p::WHITE, scale, -4.0);
}

/// The first reply: a sheet that comes out of the envelope that filled the lens.
fn plea(c: &Canvas, ctx: &Ctx, t: f32) {
    let age = t - b(cues::LETTERS);
    // knocked out of the way by the next one
    let knock = ease::in_back(seg(t, b(cues::STOP) + FALL - 0.04, b(cues::STOP) + FALL + 0.26), 1.4);
    if knock >= 1.0 { return; }
    let out = spring::Spring::settle(0.52, 0.55).step(age - 0.04);
    let r = Rect::from_xywh(260.0, 78.0, 1400.0, 690.0);
    c.save();
    c.translate((960.0 - 900.0 * knock, lerp(900.0, r.center_y(), out) + 760.0 * knock));
    c.rotate(-1.4 - 38.0 * knock + 3.0 * spring::kick(age, 2.0, 4.0), None);
    let squash = 0.3 * ease::smooth(seg(t, b(cues::STOP), b(cues::STOP) + FALL));
    c.scale((lerp(0.55, 1.0, out) * (1.0 + squash * 0.3), lerp(0.2, 1.0, out) * (1.0 - squash)));
    c.translate((-960.0, -r.center_y()));
    art::card(c, r, 46.0, p::WHITE, 10.0, 34.0);
    // who wrote: a small tired face
    let face = Point::new(360.0, 170.0);
    c.draw_circle(face, 44.0, &fill(p::MINT));
    c.draw_circle(face, 44.0, &stroke(p::INK, 7.0));
    for x in [-15.0f32, 15.0] { c.draw_line((face.x + x - 8.0, face.y - 6.0), (face.x + x + 8.0, face.y - 6.0), &stroke(p::INK, 6.0)); }
    c.draw_line((face.x - 14.0, face.y + 18.0), (face.x + 14.0, face.y + 18.0), &stroke(p::INK, 6.0));
    ctx.fonts.bold(46.0, "Desk 14").draw(c, 426.0, 166.0, &fill(p::INK));
    ctx.fonts.bold(38.0, "to Everyone (412)").draw(c, 426.0, 212.0, &fill(p::VIOLET));
    c.draw_line((320.0, 244.0), (1600.0, 244.0), &stroke(alpha(p::INK, 0.18), 5.0));
    let say = Say { size: 152.0, center: Point::new(960.0, 428.0), leading: 172.0, ink: p::INK, mark: p::BUTTER, mark_ink: p::INK, arrive: Arrive::Rise };
    let q = cues::REMOVE;
    let laid = words::layout(ctx, &[&[("Please", q), ("remove", q + 0.25), ("me", q + 0.5)], &[("from", q + 0.75), ("this", q + 1.0), ("list.", q + 1.25)]], &say);
    for (w, at) in &laid {
        if w.0 != "me" {
            words::word(c, ctx, t, w.0, at, &say, false, b(w.1), |_, g| g);
            continue;
        }
        // "me" wants out: it hops off toward the edge of the page, and is hauled back
        let e = t - b(cues::ESCAPE);
        let go = spring::Spring::settle(0.6, 0.3).act(e, 0.12) * (1.0 - ease::in_out_quart(seg(e, 0.3, 0.52)));
        let hop = (std::f32::consts::PI * (e / 0.3).clamp(0.0, 1.0)).sin();
        c.save();
        c.translate((170.0 * go, -60.0 * hop));
        c.rotate(12.0 * go, Some(Point::new(at.rect.center_x(), at.baseline)));
        words::word(c, ctx, t, w.0, at, &say, e > -0.1, b(w.1), |_, g| g);
        c.restore();
    }
    stamp(c, ctx, t, Point::new(960.0, 694.0), 62.0, cues::STAMP_1, p::PLUM);
    c.restore();
}

/// The second reply: a slab that falls on the first one.
fn bellow(c: &Canvas, ctx: &Ctx, t: f32) {
    let start = b(cues::STOP);
    if t < start { return; }
    let land = t - start - FALL;
    let fall = ease::in_cubic((t - start) / FALL);
    let squash = 0.12 * spring::hit(land, 3.0, 8.0) * if land >= 0.0 { 1.0 } else { 0.0 };
    let r = Rect::from_xywh(190.0, 70.0, 1540.0, 800.0);
    c.save();
    c.translate((960.0, lerp(-900.0, 0.0, fall) + r.bottom));
    c.rotate(1.2 * spring::kick(land, 2.2, 5.0), None);
    c.scale((1.0 + squash * 0.5, 1.0 - squash + 0.14 * (1.0 - fall)));
    c.translate((-960.0, -r.bottom));
    art::card(c, r, 70.0, p::CORAL, 14.0, 44.0);
    // alarm stripes along the top edge
    c.save();
    c.clip_path(&art::round(r, 70.0), None, true);
    for i in 0..30 {
        let x = 150.0 + 110.0 * i as f32 + (t * 60.0) % 110.0 - 110.0;
        c.draw_line((x, 60.0), (x - 70.0, 134.0), &stroke(p::BUTTER, 44.0));
    }
    c.draw_line((190.0, 134.0), (1730.0, 134.0), &stroke(p::INK, 9.0));
    c.restore();
    // STOP: the letters hit like a row of posts, then stand still
    let stop = ctx.fonts.black(410.0, "STOP");
    for (dy, color) in [(16.0, p::INK), (0.0, p::WHITE)] {
        stop.draw_with(c, 960.0 - stop.width / 2.0, 492.0 + dy, &fill(color), |g| {
            let d = land - 0.035 * g.i as f32;
            let s = if d >= 0.0 { 0.22 * spring::hit(d, 3.4, 9.0) } else { 0.0 };
            film::text::Gx { sy: 1.0 - s, sx: 1.0 + s * 0.6, dy: s * 140.0, ..Default::default() }
        });
    }
    let small = ctx.fonts.black(178.0, "REPLYING");
    let all = ctx.fonts.black(178.0, "ALL");
    let wide = spring::Spring::settle(0.34, 0.6).step(t - b(cues::ALL));
    let stretch = lerp(1.0, 1.7, wide);
    let total = small.width + 46.0 + all.width * stretch;
    let x = 960.0 - total / 2.0;
    let pop = spring::Spring::settle(0.46, 0.35).step(t - b(cues::REPLYING));
    if t >= b(cues::REPLYING) {
        c.save();
        c.translate((x + small.width / 2.0, 690.0));
        c.scale((pop, pop));
        small.draw_mid(c, 0.0, 12.0, &fill(p::INK));
        small.draw_mid(c, 0.0, 0.0, &fill(p::WHITE));
        c.restore();
    }
    if t >= b(cues::ALL) {
        // "ALL" takes all the room it can get
        c.save();
        c.translate((x + small.width + 46.0, 690.0));
        c.scale((stretch, 1.0 + 0.18 * spring::hit(t - b(cues::ALL), 2.8, 7.0)));
        all.draw(c, 0.0, 12.0, &fill(p::INK));
        all.draw(c, 0.0, 0.0, &fill(p::BUTTER));
        c.restore();
    }
    stamp(c, ctx, t, Point::new(960.0, 866.0), 66.0, cues::STAMP_2, p::INK);
    c.restore();
}

impl Scene for Letters {
    fn draw(&self, c: &Canvas, t: f32, ctx: &Ctx) {
        let stop = b(cues::STOP) + FALL;
        let alarm = ease::smooth(seg(t, stop - 0.05, stop + 0.2));
        fx::ground(c, mix(p::LILAC, p::PEACH, alarm), alpha(p::PLUM, 0.34), t, Some((Point::new(960.0, 700.0), t - stop)));
        let cam = camera(t);
        c.save();
        cam.layer(c, 0.6);
        fx::rays(c, Point::new(960.0, 620.0), 20, t * 0.12, alpha(p::WHITE, 0.14 + 0.10 * alarm));
        c.restore();
        c.save();
        cam.apply(c);
        art::pile(c, t, 1150.0, stop);
        plea(c, ctx, t);
        bellow(c, ctx, t);
        // what the bellow really did: more mail, thrown out of it
        for i in 0..26 {
            let h = |k: f32| hash(i as f32 * 8.3 + k);
            let u = t - stop - 0.25 * h(1.0) - if i >= 13 { b(cues::ALL) - stop } else { 0.0 };
            if !(0.0..1.3).contains(&u) { continue; }
            let side = if h(2.0) < 0.5 { -1.0 } else { 1.0 };
            let x = 960.0 + side * (760.0 + (260.0 + 500.0 * h(3.0)) * u);
            let y = 820.0 - (1100.0 + 900.0 * h(4.0)) * u + 1700.0 * u * u;
            c.save();
            c.translate((x, y));
            c.rotate(side * 400.0 * u * (0.4 + h(5.0)), None);
            art::envelope(c, 90.0 + 70.0 * h(6.0), 10.0 * (u * 20.0).sin(), if i % 3 == 0 { 0.9 } else { 0.0 }, p::PAPER);
            c.restore();
        }
        c.restore();
        // the envelope that filled the lens opens and drops away
        let open = seg(t, b(cues::LETTERS), b(cues::LETTERS) + 0.3);
        if open < 1.0 {
            let k = ease::in_back(open, 1.2);
            c.save();
            c.translate((960.0, 560.0 + 1500.0 * k));
            c.rotate(14.0 * k, None);
            art::envelope(c, 2560.0 - 1400.0 * k, 30.0 * k, ease::smooth(open * 2.0), p::PAPER);
            c.restore();
        }
    }
    fn motion(&self, t: f32) -> f32 {
        let (a, s) = (t - b(cues::LETTERS), t - b(cues::STOP));
        if a < 0.4 || (0.0..0.5).contains(&s) { 44.0 } else { 7.0 }
    }
}
