//! Parts the scenes share: the show header, the replay card, the speaker, the blanket that
//! wipes the lens, and words that arrive one beat at a time, each with its own weight.
use super::art;
use crate::engine::Ctx;
use crate::glass;
use crate::soft::Soft;
use crate::text::{Gx, Weight};
use crate::theme::{self, alpha, fill, stroke};
use crate::{ease, spring, time};
use skia_safe::{Canvas, Color, PathBuilder, Point, RRect, Rect};

/// Phone apps cover the edges: keep what must be read inside x 64..1016, y 256..1540.
pub const LEFT: f32 = 64.0;
pub const WIDTH: f32 = 952.0;

/// The show's name tag. The dot beats; `jolt` seconds since something bumped it.
pub fn header(c: &Canvas, ctx: &Ctx, t: f32, jolt: f32) {
    let r = Rect::from_xywh(LEFT, 264.0, 560.0, 88.0);
    c.save();
    c.translate((0.0, -30.0 * spring::kick(jolt, 2.4, 5.0)));
    c.rotate(7.0 * spring::kick(jolt, 1.9, 4.0), Some(Point::new(r.left, r.center_y())));
    glass::pane(c, r, 44.0, alpha(theme::CREAM, 0.88), 1.0);
    let k = 1.0 + 0.35 * spring::hit(t % time::B, 3.0, 9.0);
    c.draw_circle((r.left + 50.0, r.center_y()), 15.0 * k, &fill(theme::TANGERINE));
    ctx.fonts.black(44.0, "THE SNOOZE DESK").draw(c, r.left + 88.0, r.center_y() + 16.0, &fill(theme::INK));
    c.restore();
}

/// The card with the replay. `u` is seconds into the replay, `zoom` pushes in on `focus`.
pub const CARD: Rect = Rect { left: LEFT, top: 390.0, right: LEFT + WIDTH, bottom: 1010.0 };

pub fn replay(c: &Canvas, ctx: &Ctx, t: f32, u: f32, minutes: f32, zoom: f32, focus: Point, over: impl FnOnce(&Canvas)) {
    let rr = RRect::new_rect_xy(CARD, 56.0, 56.0);
    let mut shade = fill(alpha(theme::INK, 0.30));
    shade.set_mask_filter(skia_safe::MaskFilter::blur(skia_safe::BlurStyle::Normal, 26.0, true));
    c.draw_rrect(RRect::new_rect_xy(CARD.with_offset((0.0, 24.0)), 56.0, 56.0), &shade);
    c.save();
    c.clip_rrect(rr, None, true);
    c.translate((CARD.left, CARD.top));
    // zoom about `focus` (card coordinates), with a slow float inside the frame
    let zoom = zoom * (1.05 + 0.025 * (t * 0.9).sin());
    c.translate((focus.x + (t * 0.7).sin() * 12.0, focus.y + (t * 0.55).cos() * 6.0));
    c.scale((zoom, zoom));
    c.translate((-focus.x, -focus.y));
    art::bedroom(c, t, u, minutes);
    over(c);
    c.restore();
    c.draw_rrect(rr, &stroke(theme::INK, 10.0));
    // while the time runs away the big clock says it, so the badge steps aside
    let away = if minutes > 292.0 { 0.0 } else { ease::in_back(minutes / 20.0, 1.6) };
    if away >= 1.0 { return; }
    c.save();
    let tag = Rect::from_xywh(CARD.left + 28.0, CARD.top + 28.0, 288.0, 76.0);
    c.translate((tag.center_x(), tag.center_y()));
    c.scale((1.0 - away, 1.0 - away));
    c.translate((-tag.center_x(), -tag.center_y()));
    glass::pane(c, tag, 38.0, alpha(theme::INK, 0.62), 1.0);
    // the badge shows the time in the room, so a time skip reads
    let now = 7 * 60 + minutes.round() as i32;
    let label = format!("REPLAY {}:{:02}", now / 60, now % 60);
    ctx.fonts.black(38.0, &label).draw_mid(c, tag.center_x(), tag.center_y() + 14.0, &fill(theme::CREAM));
    c.restore();
}

/// A speech bubble: a soft body and the tail that sticks to the speaker.
pub fn bubble(c: &Canvas, body: &Soft, color: Color, tail: Option<Point>) {
    if let Some(to) = tail {
        let base = Point::new((to.x + 40.0).max(body.rect.left + 110.0), body.rect.bottom - 8.0);
        let mut p = PathBuilder::new();
        p.move_to((base.x - 56.0, base.y));
        p.quad_to((base.x - 40.0, (base.y + to.y) / 2.0 + 10.0), to);
        p.quad_to((base.x + 6.0, (base.y + to.y) / 2.0 + 18.0), (base.x + 56.0, base.y));
        p.close();
        let p = p.detach();
        c.draw_path(&p, &fill(color));
        c.draw_path(&p, &stroke(theme::INK, 9.0));
    }
    body.draw(c, color);
}

/// Mo bottom left with his name tag. `land` is when he arrives; he talks while `talk` > 0.
pub fn speaker(c: &Canvas, ctx: &Ctx, t: f32, at: Point, mood: art::Mood, land: f32, talk: f32, label: &str, tag: Color, ink: Color) {
    let age = t - land;
    let k = spring::Spring::settle(0.55, 0.75).act(age, 0.06);
    let squash = 0.16 * spring::hit(age - 0.12, 3.0, 7.0) * if age > 0.12 { 1.0 } else { 0.0 };
    art::mo(c, Point::new(at.x, at.y + 460.0 * (1.0 - k)), 82.0, mood, t, talk, squash);
    // the tag follows him by a few frames
    let pop = spring::Spring::settle(0.5, 0.5).step(age - 0.08);
    if pop > 0.01 {
        let line = ctx.fonts.black(52.0, label);
        let r = Rect::from_xywh(at.x + 116.0, at.y - 44.0, line.width + 56.0, 96.0);
        c.save();
        c.translate((r.left, r.center_y()));
        c.scale((pop, pop));
        c.rotate(-6.0 * (1.0 - pop) + 1.2 * (t * 2.3).sin(), None);
        c.translate((-r.left, -r.center_y()));
        c.draw_round_rect(r, 48.0, 48.0, &fill(tag));
        c.draw_round_rect(r, 48.0, 48.0, &stroke(theme::INK, 6.0));
        line.draw(c, r.left + 28.0, r.center_y() + 19.0, &fill(ink));
        c.restore();
    }
}

/// The blanket pulled over the lens. `u` runs 0 (below the frame) to 1 (gone above it);
/// at 0.5 it covers everything, which is where the cut hides.
pub fn blanket(c: &Canvas, t: f32, u: f32) {
    if u <= 0.0 || u >= 1.0 { return; }
    let h = 2500.0;
    let top = if u < 0.5 { 2000.0 - 2200.0 * ease::in_cubic(u * 2.0) } else { -200.0 - (h + 100.0) * ease::out_cubic(u * 2.0 - 1.0) };
    let wave = |x: f32, k: f32| (x * 0.008 + t * 9.0 + k).sin() * 46.0;
    let mut p = PathBuilder::new();
    p.move_to((-60.0, top + wave(0.0, 0.0)));
    for i in 1..=12 {
        let x = -60.0 + i as f32 * 100.0;
        p.line_to((x, top + wave(x, 0.0) - 90.0 * (std::f32::consts::PI * i as f32 / 12.0).sin()));
    }
    for i in (0..=12).rev() {
        let x = -60.0 + i as f32 * 100.0;
        p.line_to((x, top + h + wave(x, 2.0)));
    }
    p.close();
    let p = p.detach();
    c.draw_path(&p, &fill(theme::PINE));
    c.save();
    c.clip_path(&p, None, true);
    for i in 0..9 {
        let x = -100.0 + i as f32 * 160.0;
        let mut fold = PathBuilder::new();
        fold.move_to((x + wave(x, 1.0), top + 60.0));
        fold.cubic_to((x + 90.0, top + h * 0.3), (x - 70.0, top + h * 0.6), (x + 40.0 + wave(x, 3.0), top + h));
        c.draw_path(&fold.detach(), &stroke(alpha(theme::MINT, 0.28), 44.0));
    }
    c.restore();
    c.draw_path(&p, &stroke(theme::INK, 16.0));
}

/// A word and the beat it arrives on.
pub type Word = (&'static str, f64);

/// The weight a word arrives with.
#[derive(Clone, Copy, PartialEq)]
pub enum Arrive {
    /// light: floats up and overshoots
    Rise,
    /// heavy: falls from above, lands late and squashes
    Drop,
    /// a machine: snaps in from the side
    Snap,
    /// sleepy: tips over into place
    Flop,
}

#[derive(Clone, Copy)]
pub struct Say {
    pub size: f32,
    /// centre of the block
    pub center: Point,
    pub leading: f32,
    pub ink: Color,
    /// marker behind the word being said, and the ink on it
    pub mark: Color,
    pub mark_ink: Color,
    pub arrive: Arrive,
}

/// Where a word ended up, for scenes that act on one word.
#[derive(Clone, Copy)]
pub struct Placed {
    pub rect: Rect,
    pub x: f32,
    pub baseline: f32,
    pub size: f32,
}

/// Lay the lines out; the position of every word is known before it appears.
pub fn layout(ctx: &Ctx, lines: &[&[Word]], s: &Say) -> Vec<(Word, Placed)> {
    let gap = |size: f32| size * 0.27;
    let width = |line: &[Word], size: f32| line.iter().map(|w| ctx.fonts.line(Weight::Black, size, w.0).width).sum::<f32>() + gap(size) * (line.len() as f32 - 1.0);
    // one size for the whole block, small enough for its widest line
    let widest = lines.iter().map(|l| width(l, s.size)).fold(0.0f32, f32::max);
    let size = if widest > WIDTH - 88.0 { s.size * (WIDTH - 88.0) / widest } else { s.size };
    let mut out = vec![];
    let top = s.center.y - s.leading * (lines.len() as f32 - 1.0) * 0.5 + size * 0.36;
    for (i, line) in lines.iter().enumerate() {
        let baseline = top + s.leading * i as f32;
        let mut x = s.center.x - width(line, size) * 0.5;
        for &w in line.iter() {
            let adv = ctx.fonts.line(Weight::Black, size, w.0).width;
            out.push((w, Placed { rect: Rect::new(x, baseline - size * 0.78, x + adv, baseline + size * 0.24), x, baseline, size }));
            x += adv + gap(size);
        }
    }
    out
}

/// Letter `i` of a word that arrived `age` seconds ago. Letters follow each other by 35 ms.
pub fn arrival(how: Arrive, age: f32, i: usize, size: f32) -> Gx {
    let a = age - 0.022 * i as f32;
    let mut g = Gx::default();
    if a < 0.0 && i > 0 {
        g.alpha = 0.0;
        return g;
    }
    match how {
        Arrive::Rise => {
            let k = spring::Spring::settle(0.34, 0.6).step(a + 0.02);
            g.dy = (0.28 * size).min(60.0) * (1.0 - k);
            g.sx = 0.82 + 0.18 * k;
            g.sy = 0.82 + 0.18 * k + 0.1 * spring::kick(a, 2.6, 8.0);
        }
        Arrive::Drop => {
            let fall = 0.12;
            let k = ease::in_cubic(a / fall);
            let squash = 0.24 * spring::hit(a - fall, 3.4, 10.0) * if a >= fall { 1.0 } else { 0.0 };
            g.dy = -(0.6 * size).min(80.0) * (1.0 - k) + squash * size * 0.2;
            g.sx = 1.0 + squash * 0.3;
            g.sy = 1.0 - squash + 0.12 * (1.0 - k).max(0.0);
        }
        Arrive::Snap => {
            let k = spring::Spring::settle(0.78, 0.2).step(a + 0.02);
            g.dx = -(0.3 * size).min(48.0) * (1.0 - k);
            g.sx = 1.0 + 0.12 * (1.0 - k).max(0.0);
        }
        Arrive::Flop => {
            let k = spring::Spring::settle(0.4, 0.8).step(a + 0.02);
            g.rot = -26.0 * (1.0 - k);
            g.dy = -(0.2 * size).min(36.0) * (1.0 - k);
            g.sx = 0.85 + 0.15 * k;
            g.sy = 0.85 + 0.15 * k;
        }
    }
    g
}

/// Draw one word that arrived at `since`; `extra` moves single letters after that.
pub fn word(c: &Canvas, ctx: &Ctx, t: f32, text: &str, p: &Placed, s: &Say, marked: bool, since: f32, extra: impl Fn(usize, Gx) -> Gx) {
    let age = t - since;
    if age < 0.0 { return; }
    // the marker is already there when the first letter lands on it
    let k = spring::Spring::settle(0.45, 0.35).step(age + 0.07);
    if marked {
        let r = p.rect.with_outset((14.0, 2.0));
        let r = Rect::from_xywh(r.center_x() - r.width() * k / 2.0, r.center_y() - r.height() * k / 2.0, r.width() * k, r.height() * k);
        c.draw_round_rect(r, 22.0, 22.0, &fill(s.mark));
    }
    let ink = if marked && k > 0.5 { s.mark_ink } else { s.ink };
    ctx.fonts.black(p.size, text).draw_with(c, p.x, p.baseline, &fill(ink), |g| extra(g.i, arrival(s.arrive, age, g.i, p.size)));
}

/// The words of `laid`, with the newest one marked until `hold` seconds after it.
pub fn say(c: &Canvas, ctx: &Ctx, t: f32, laid: &[(Word, Placed)], s: &Say, skip: &[&str]) {
    let now = laid.iter().filter(|(w, _)| t >= time::b(w.1)).map(|(w, _)| w.1).fold(f64::MIN, f64::max);
    for (w, p) in laid {
        if skip.contains(&w.0) { continue; }
        let marked = w.1 == now && t < time::b(now) + time::B * 1.6;
        word(c, ctx, t, w.0, p, s, marked, time::b(w.1), |_, g| g);
    }
}

/// How hard Mo is talking: a flap while words are arriving.
pub fn talking(t: f32, first: f64, last: f64) -> f32 {
    if t < time::b(first) || t > time::b(last) + time::B { 0.0 } else { (t * 23.0).sin().abs() }
}
