//! Shared parts: the narrator's lower third, gradients, soft light and small geometry.
#![allow(deprecated)] // gradient_shader is deprecated but still the short form
use crate::palette;
use film::engine::Ctx;
use film::text::Gx;
use film::theme::{alpha, fill, stroke};
use film::time::b;
use film::{ease, spring};
use skia_safe::{gradient_shader, image_filters, BlurStyle, Canvas, Color, MaskFilter, Paint, PathBuilder, Point, Rect, TileMode};

/// Text stays inside x 64..1016, y 256..1540.
pub const LEFT: f32 = 104.0;

pub fn pt(x: f32, y: f32) -> Point { Point::new(x, y) }

pub fn lin(a: Point, z: Point, cols: &[Color]) -> Paint {
    // opaque paint: a gradient that starts clear must not fade the whole thing
    let mut p = fill(Color::BLACK);
    p.set_shader(gradient_shader::linear((a, z), cols, None, TileMode::Clamp, None, None));
    p
}
pub fn rad(at: Point, r: f32, cols: &[Color]) -> Paint {
    let mut p = fill(Color::BLACK);
    p.set_shader(gradient_shader::radial(at, r.max(1.0), cols, None, TileMode::Clamp, None, None));
    p
}
pub fn soft(color: Color, blur: f32) -> Paint {
    let mut p = fill(color);
    p.set_mask_filter(MaskFilter::blur(BlurStyle::Normal, blur, true));
    p
}
pub fn oval(c: &Canvas, x: f32, y: f32, rx: f32, ry: f32, p: &Paint) { c.draw_oval(Rect::new(x - rx, y - ry, x + rx, y + ry), p); }

/// A light that fades to nothing.
pub fn light(c: &Canvas, at: Point, r: f32, color: Color, a: f32) {
    c.draw_circle(at, r, &rad(at, r, &[alpha(color, a), alpha(color, a * 0.35), alpha(color, 0.0)]));
}

/// Draw `f` out of focus by `blur` px.
pub fn defocus(c: &Canvas, blur: f32, f: impl FnOnce(&Canvas)) {
    if blur < 0.4 { return f(c); }
    let mut p = Paint::default();
    p.set_image_filter(image_filters::blur((blur, blur), TileMode::Clamp, None, None));
    c.save_layer(&skia_safe::canvas::SaveLayerRec::default().paint(&p));
    f(c);
    c.restore();
}

/// The darkening behind the narrator's words.
pub fn scrim(c: &Canvas, top: f32, strength: f32) {
    let r = Rect::new(-300.0, top, 1380.0, 2200.0);
    c.draw_rect(r, &lin(pt(0.0, top), pt(0.0, top + 420.0), &[alpha(palette::NIGHT, 0.0), alpha(palette::NIGHT, 0.86 * strength)]));
}

/// The narrator's small label over a line, with the rule that draws itself beside the block.
#[allow(clippy::too_many_arguments)]
pub fn kicker(c: &Canvas, ctx: &Ctx, t: f32, label: &str, y: f32, rule: f32, since: f64, until: f64) {
    let age = t - b(since);
    let gone = ease::in_back((t - b(until)) / 0.26, 1.6);
    if age < 0.0 || gone >= 1.0 { return; }
    let k = spring::Spring::settle(0.82, 0.55).step(age);
    let bar = Rect::from_xywh(LEFT - 40.0, y - 30.0, 9.0, rule * k * (1.0 - gone));
    c.draw_round_rect(bar, 4.5, 4.5, &fill(palette::CHEESE));
    let mut x = LEFT - gone * 700.0;
    for (i, ch) in label.chars().enumerate() {
        let glyph = ctx.fonts.bold(36.0, &ch.to_string());
        let a = ease::out_cubic((age - 0.018 * i as f32) / 0.2);
        if ch != ' ' { glyph.draw(c, x, y, &fill(alpha(palette::CHEESE, a))); }
        x += if ch == ' ' { 18.0 } else { glyph.width + 6.0 };
    }
}

/// How one letter behaves after it has risen: (word index, letter index, age of the word).
pub type Act<'a> = &'a dyn Fn(usize, usize, f32) -> Gx;
pub fn calm(_: usize, _: usize, _: f32) -> Gx { Gx::default() }

pub struct Narr {
    pub x: f32,
    pub y: f32,
    pub size: f32,
    pub ink: Color,
    /// beat at which the line leaves, faster than it came
    pub until: f64,
}

/// A line whose words rise out of the baseline on their beats.
pub fn narrate(c: &Canvas, ctx: &Ctx, t: f32, words: &[(&str, f64)], n: &Narr, act: Act) {
    let gone = ease::in_back((t - b(n.until)) / 0.26, 1.6);
    if gone >= 1.0 { return; }
    let mut x = n.x - gone * 1200.0;
    for (w, &(text, beat)) in words.iter().enumerate() {
        let line = ctx.fonts.black(n.size, text);
        let age = t - b(beat);
        if age >= 0.0 {
            let mut shade = soft(alpha(palette::INK, 0.55), 12.0);
            shade.set_style(skia_safe::PaintStyle::Fill);
            c.save();
            // letters come up from behind the baseline, then are free of it
            if age < 0.3 { c.clip_rect(Rect::new(x - 40.0, n.y - n.size * 1.3, x + line.width + 40.0, n.y + n.size * 0.3), None, true); }
            for (paint, dy) in [(shade, 8.0), (fill(n.ink), 0.0)] {
                line.draw_with(c, x, n.y + dy, &paint, |g| {
                    let k = spring::Spring::settle(0.56, 0.42).step(age - 0.024 * g.i as f32);
                    let mut m = act(w, g.i, age);
                    m.dy += (1.0 - k) * n.size * 1.15;
                    m.alpha *= (k * 3.0).clamp(0.0, 1.0);
                    m
                });
            }
            c.restore();
        }
        x += line.width + n.size * 0.26;
    }
}

/// Warm steam: slow wisps, puffed by a hit `jolt` seconds ago.
pub fn steam(c: &Canvas, t: f32, at: Point, size: f32, jolt: f32, strength: f32) {
    let puff = 1.0 + 1.4 * spring::kick(jolt, 1.2, 2.6).max(0.0);
    for i in 0..3 {
        let h = i as f32;
        let phase = (t * 0.34 + h * 0.37).fract();
        let x = at.x + (h - 1.0) * 92.0 * size;
        let y = at.y - phase * 250.0 * size * puff;
        let sway = |k: f32| (t * 1.7 + h * 2.1 + k).sin() * 46.0 * size * puff;
        let mut p = PathBuilder::new();
        p.move_to((x, y));
        p.cubic_to((x + sway(0.0), y - 70.0 * size), (x - sway(1.3), y - 150.0 * size), (x + sway(2.4) * 0.5, y - 230.0 * size));
        let mut s = stroke(alpha(palette::CREAM, strength * (std::f32::consts::PI * phase).sin()), 26.0 * size * puff);
        s.set_mask_filter(MaskFilter::blur(BlurStyle::Normal, 15.0 * size, true));
        c.draw_path(&p.detach(), &s);
    }
}
