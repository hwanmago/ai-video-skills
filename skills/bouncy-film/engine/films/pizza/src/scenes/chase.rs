//! Beats 25-28. Politeness ends: both strike, the cheese stretches, snaps, and the slice is
//! thrown into the air.
use super::kit::{pt, soft};
use super::slice::{self, Slice};
use super::{dog, hand, standoff, Scene};
use crate::{cues, palette};
use film::camera::Camera;
use film::engine::Ctx;
use film::text::Gx;
use film::theme::{alpha, stroke};
use film::time::{b, seg};
use film::{ease, fx, spring};
use skia_safe::{Canvas, PathBuilder, Rect};

pub struct Tug;

/// How far the pair have dragged the slice from the middle: left, right, left.
fn yank(t: f32) -> f32 {
    let go = |at: f64, d: f32| d * spring::Spring::settle(0.4, 0.3).step(t - b(at));
    go(25.5, -90.0) + go(26.0, 200.0) + go(26.5, -230.0) + go(27.0, 190.0) + go(cues::SNAP, -70.0)
}
/// Where the slice is while both hold it.
fn held(t: f32) -> (f32, f32) {
    let x0 = standoff::slice_x(b(cues::STRIKE));
    let x = x0 + (540.0 - x0) * ease::out_cubic(seg(t, b(cues::STRIKE), b(26.0))) + yank(t);
    (x, 930.0 - 30.0 * ease::smooth(seg(t, b(26.0), b(cues::SNAP))))
}

/// The two hands, rushing in before the strike and pulling after it.
pub fn grab(c: &Canvas, t: f32) {
    let come = ease::in_cubic(seg(t, b(24.55), b(cues::STRIKE)));
    if come <= 0.0 { return; }
    let (x, y) = if t < b(cues::STRIKE) { (standoff::slice_x(t), 960.0) } else { held(t) };
    let strain = seg(t, b(25.5), b(cues::SNAP));
    let pull = 1.0 + 0.26 * strain;
    let recoil = ease::out_back(seg(t, b(cues::SNAP), b(cues::SNAP) + 0.24), 2.0);
    let jitter = (t * 71.0).sin() * 7.0 * strain * (1.0 - recoil);
    let reach = 168.0 * pull + 760.0 * (1.0 - come) + 420.0 * recoil;
    hand::draw(c, hand::A, pt(x - reach, y + 30.0 + jitter), -118.0, 0.8, 0.9 - 0.75 * come + recoil, t * 3.0, true);
    hand::draw(c, hand::B, pt(x + reach, y - 40.0 - jitter), 62.0, 0.8, 0.9 - 0.75 * come + recoil, t * 3.0 + 2.0, false);
}

fn world(c: &Canvas, t: f32, ctx: &Ctx) {
    let punch = ease::out_expo(seg(t, b(cues::STRIKE), b(cues::STRIKE) + 0.3));
    let from = standoff::camera(b(cues::STRIKE));
    let mut cam = Camera::at(from.x + (540.0 - from.x) * punch, from.y + (950.0 - from.y) * punch, from.zoom * 1.09 + (1.02 + 0.13 * ease::in_quad(seg(t, b(26.0), b(cues::SNAP))) - from.zoom * 1.09) * punch)
        .drift(t, 4.0, 1.2)
        .shaken(t, b(cues::STRIKE), 44.0)
        .shaken(t, b(25.5), 34.0)
        .shaken(t, b(26.5), 18.0)
        .shaken(t, b(27.0), 22.0)
        .shaken(t, b(cues::SNAP), 46.0);
    cam.rot += yank(t) * 0.016;
    c.save();
    cam.layer(c, 0.6);
    standoff::top_down(c, t);
    c.restore();
    // lines of force behind the fight
    c.save();
    cam.layer(c, 0.8);
    let flash = spring::hit(t - b(cues::STRIKE), 0.0, 5.0).max(0.0) * if t >= b(cues::STRIKE) { 1.0 } else { 0.0 };
    fx::rays(c, pt(540.0, 930.0), 18, t * 0.9, alpha(palette::CHEESE, 0.11 + 0.3 * flash));
    fx::burst(c, pt(540.0, 930.0), 430.0 + 60.0 * (t * 18.0).sin(), 700.0, 22, t * 1.7, alpha(palette::CREAM, 0.45), 14.0);
    c.restore();
    c.save();
    cam.apply(c);
    let (x, y) = held(t);
    let strain = seg(t, b(25.5), b(cues::SNAP));
    let snap = seg(t, b(cues::SNAP), b(cues::SNAP) + 0.22);
    let flight = seg(t, b(cues::SNAP), b(cues::DOG));
    // strands back to the box, thinner the further they are pulled
    for (i, (ax, ay, dx)) in [(380.0f32, 1190.0f32, -90.0f32), (560.0, 1240.0, 0.0), (720.0, 1170.0, 90.0)].into_iter().enumerate() {
        slice::strand(c, pt(ax, ay), pt(x + dx, y + 90.0 - 40.0 * i as f32 * 0.5), 72.0 - 34.0 * strain, 70.0 - 40.0 * strain, snap);
    }
    let flung = ease::in_quad(flight);
    let slice = Slice { at: pt(x, y - 1300.0 * flung), scale: 0.96 + 0.3 * flung, pull: (1.0 + 0.3 * strain + 0.06 * (t * 40.0).sin() * strain) * (1.0 - snap) + (1.0 - 0.12 * spring::kick(t - b(cues::SNAP), 3.0, 5.0)) * snap, rot: yank(t) * 0.03 + 70.0 * flight, lift: 500.0 * flung, eyes: 1.25, look: ((t * 13.0).sin(), (t * 17.0).cos() * 0.6), ..Default::default() };
    grab(c, t);
    // once the camera tilts, the only slice is the one up there
    if t < b(27.72) { slice::draw(c, &slice); }
    for (at, px) in [(cues::STRIKE, -230.0), (25.5, 230.0), (cues::SNAP, 0.0)] {
        fx::confetti(c, pt(x + px, y), t - b(at), 18, 900.0);
    }
    // drops of cheese where it broke
    if t > b(cues::SNAP) {
        let u = t - b(cues::SNAP);
        for i in 0..9 {
            let a = i as f32 * 0.72;
            let mut drop = PathBuilder::new();
            drop.move_to((540.0 + a.cos() * 200.0 * u * 4.0, 1060.0 + a.sin() * 100.0 * u * 4.0 + 900.0 * u * u));
            drop.r_line_to((a.cos() * 20.0, a.sin() * 20.0 + 16.0));
            c.draw_path(&drop.detach(), &stroke(palette::CHEESE, 26.0 - i as f32 * 1.6));
        }
    }
    c.restore();
    words(c, t, ctx);
}

fn words(c: &Canvas, t: f32, ctx: &Ctx) {
    let size = 250.0;
    let gone = ease::in_back(seg(t, b(cues::SNAP), b(cues::SNAP) + 0.2), 2.0);
    for (beat, x, y, tilt, side) in [(cues::STRIKE, 80.0, 500.0, -7.0, -1.0f32), (25.5, 0.0, 1490.0, 6.0, 1.0)] {
        let age = t - b(beat);
        if age < 0.0 || gone >= 1.0 { continue; }
        let line = ctx.fonts.black(size, "MINE.");
        let x = if side > 0.0 { 1000.0 - line.width } else { x };
        let k = ease::out_back(seg(age, 0.0, 0.14), 2.6);
        let shake = spring::kick(t - b(26.5), 4.0, 5.0) + spring::kick(t - b(27.0), 4.0, 5.0);
        c.save();
        c.translate((x + line.width / 2.0 + side * 1100.0 * gone + side * 18.0 * shake, y - 80.0));
        c.rotate(tilt, None);
        let s = 2.3 - 1.3 * k;
        c.scale((s, s));
        c.translate((-line.width / 2.0, 80.0));
        let mut shade = soft(alpha(palette::INK, 0.8), 14.0);
        shade.set_style(skia_safe::PaintStyle::Fill);
        line.draw(c, 6.0, 18.0, &shade);
        line.draw_with(c, 0.0, 0.0, &stroke(palette::TOMATO_DARK, 30.0), |g| Gx { dy: -18.0 * spring::kick(age - 0.03 * g.i as f32, 3.0, 7.0), ..Default::default() });
        line.draw_with(c, 0.0, 0.0, &film::theme::fill(if side < 0.0 { palette::CREAM } else { palette::CHEESE }), |g| Gx { dy: -18.0 * spring::kick(age - 0.03 * g.i as f32, 3.0, 7.0), ..Default::default() });
        c.restore();
    }
}

impl Scene for Tug {
    fn draw(&self, c: &Canvas, t: f32, ctx: &Ctx) {
        // the camera tilts up after the thrown slice
        let tilt = ease::in_out_quart(seg(t, b(27.7), b(cues::DOG)));
        c.save();
        c.translate((0.0, 1920.0 * tilt));
        c.clip_rect(Rect::from_wh(1080.0, 1920.0), None, false);
        world(c, t, ctx);
        c.restore();
        if tilt > 0.0 {
            c.save();
            c.translate((0.0, 1920.0 * (tilt - 1.0)));
            c.clip_rect(Rect::from_wh(1080.0, 1920.0), None, false);
            dog::world(c, t, ctx);
            c.restore();
        }
    }
    fn motion(&self, t: f32) -> f32 { if t > b(27.7) { 56.0 } else if t < b(25.8) || t > b(cues::SNAP) { 48.0 } else { 26.0 } }
}
