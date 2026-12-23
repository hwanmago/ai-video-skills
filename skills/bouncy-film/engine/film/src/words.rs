//! Speech bubbles and words that arrive one beat at a time, each with its own weight.
use crate::engine::Ctx;
use crate::soft::Soft;
use crate::text::{Gx, Weight};
use crate::theme::{self, fill, stroke};
use crate::{ease, spring, time};
use skia_safe::{Canvas, Color, PathBuilder, Point, Rect};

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
        c.draw_path(&p, &stroke(theme::palette().ink, 9.0));
    }
    body.draw(c, color);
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
    let room = time::w() - 216.0;
    let widest = lines.iter().map(|l| width(l, s.size)).fold(0.0f32, f32::max);
    let size = if widest > room { s.size * room / widest } else { s.size };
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
#[allow(clippy::too_many_arguments)]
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
        let marked = w.1 == now && t < time::b(now) + time::beat_len() * 1.6;
        word(c, ctx, t, w.0, p, s, marked, time::b(w.1), |_, g| g);
    }
}

/// How hard Mo is talking: a flap while words are arriving.
pub fn talking(t: f32, first: f64, last: f64) -> f32 {
    if t < time::b(first) || t > time::b(last) + time::beat_len() { 0.0 } else { (t * 23.0).sin().abs() }
}
