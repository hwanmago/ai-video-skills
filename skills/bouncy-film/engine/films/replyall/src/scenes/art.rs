//! The drawings this film is made of: envelopes, the cursor who is its hero, pills and the
//! pile that grows as the replies land. Everything depends on time only.
#![allow(deprecated)] // gradient_shader is deprecated but still the short form
use crate::{cues, palette as p};
use film::engine::Ctx;
use film::theme::{alpha, fill, mix, stroke};
use film::time::{b, hash};
use film::{ease, spring};
use skia_safe::{gradient_shader, BlurStyle, Canvas, Color, MaskFilter, Path, PathBuilder, Point, RRect, Rect, TileMode};

pub fn lerp(a: f32, c: f32, k: f32) -> f32 { a + (c - a) * k }

/// A soft shadow under any path.
pub fn cast(c: &Canvas, path: &Path, dy: f32, blur: f32, a: f32) {
    let mut s = fill(alpha(p::INK, a));
    s.set_mask_filter(MaskFilter::blur(BlurStyle::Normal, blur, true));
    c.save();
    c.translate((0.0, dy));
    c.draw_path(path, &s);
    c.restore();
}

/// Fill lit from the top, then the ink outline.
pub fn inked(c: &Canvas, path: &Path, color: Color, line: f32) {
    let r = *path.bounds();
    let mut f = fill(color);
    let cols = [mix(color, p::WHITE, 0.30), color, mix(color, p::PLUM, 0.12)];
    f.set_shader(gradient_shader::linear((Point::new(r.left, r.top), Point::new(r.left + r.width() * 0.25, r.bottom)), cols.as_ref(), [0.0, 0.5, 1.0].as_ref(), TileMode::Clamp, None, None));
    c.draw_path(path, &f);
    if line > 0.0 { c.draw_path(path, &stroke(p::INK, line)); }
}

pub fn round(r: Rect, radius: f32) -> Path { Path::rrect(RRect::new_rect_xy(r, radius, radius), None) }

/// A shaded rounded box with a shadow.
pub fn card(c: &Canvas, r: Rect, radius: f32, color: Color, line: f32, shadow: f32) {
    let path = round(r, radius);
    if shadow > 0.0 { cast(c, &path, shadow, shadow * 0.8, 0.26); }
    inked(c, &path, color, line);
}

/// An envelope `w` wide about (0, 0) of the current canvas. `bend` sags its long edges in px,
/// `flap` runs 0 (shut, with its seal) to 1 (standing open).
pub fn envelope(c: &Canvas, w: f32, bend: f32, flap: f32, color: Color) {
    let h = w * 0.64;
    let (x, y) = (w / 2.0, h / 2.0);
    let line = (w * 0.022).clamp(2.5, 14.0);
    let apex_y = lerp(h * 0.10, -y - h * 0.46, flap);
    let flap_path = {
        let mut f = PathBuilder::new();
        f.move_to((-x, -y));
        f.quad_to((-x * 0.42, lerp(-y * 0.2, -y * 1.5, flap) + bend), (0.0, apex_y + bend * 0.7));
        f.quad_to((x * 0.42, lerp(-y * 0.2, -y * 1.5, flap) + bend), (x, -y));
        f.quad_to((0.0, -y + bend * 2.0), (-x, -y));
        f.close();
        f.detach()
    };
    // standing open, the flap is behind the body and shows its inside
    if flap > 0.5 { inked(c, &flap_path, mix(color, p::VIOLET, 0.35), line); }
    let mut body = PathBuilder::new();
    body.move_to((-x, -y));
    body.quad_to((0.0, -y + bend * 2.0), (x, -y));
    body.line_to((x, y));
    body.quad_to((0.0, y + bend * 2.0), (-x, y));
    body.close();
    inked(c, &body.detach(), color, line);
    let mut folds = PathBuilder::new();
    folds.move_to((-x, y));
    folds.quad_to((-x * 0.4, y * 0.25 + bend), (0.0, y * 0.08 + bend));
    folds.quad_to((x * 0.4, y * 0.25 + bend), (x, y));
    c.draw_path(&folds.detach(), &stroke(alpha(p::INK, 0.55), line * 0.7));
    if flap <= 0.5 {
        inked(c, &flap_path, mix(color, p::WHITE, 0.25), line);
        if flap < 0.2 {
            let at = Point::new(0.0, apex_y + bend * 0.7 - h * 0.04);
            c.draw_circle(at, w * 0.075, &fill(p::CORAL));
            c.draw_circle(at, w * 0.075, &stroke(p::INK, line * 0.7));
            c.draw_circle((at.x - w * 0.022, at.y - w * 0.022), w * 0.018, &fill(alpha(p::WHITE, 0.9)));
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum Mood { Calm, Happy, Wide, Sweat, Dizzy }

/// The hero: a chubby arrow pointer with eyes. `at` is its tip, `squash` presses it on the tip.
pub fn cursor(c: &Canvas, t: f32, at: Point, scale: f32, rot: f32, squash: f32, mood: Mood) {
    c.save();
    c.translate((at.x, at.y));
    c.rotate(rot, None);
    c.scale((scale * (1.0 + squash * 0.5), scale * (1.0 - squash)));
    let mut a = PathBuilder::new();
    a.move_to((0.0, 0.0));
    a.cubic_to((60.0, 40.0), (116.0, 82.0), (140.0, 104.0));
    a.quad_to((152.0, 120.0), (132.0, 124.0));
    a.line_to((88.0, 130.0));
    a.line_to((114.0, 184.0));
    a.quad_to((119.0, 196.0), (108.0, 201.0));
    a.line_to((80.0, 214.0));
    a.quad_to((69.0, 219.0), (63.0, 208.0));
    a.line_to((38.0, 154.0));
    a.line_to((14.0, 180.0));
    a.quad_to((0.0, 192.0), (-2.0, 172.0));
    a.cubic_to((-3.0, 120.0), (-4.0, 46.0), (0.0, 0.0));
    a.close();
    let a = a.detach();
    cast(c, &a, 20.0, 14.0, 0.30);
    inked(c, &a, p::WHITE, 11.0);
    // eyes blink on their own clock
    let blink = if (t * 0.61).fract() > 0.965 && mood != Mood::Wide { 0.12 } else { 1.0 };
    for (ex, ey) in [(32.0f32, 86.0f32), (72.0, 100.0)] {
        match mood {
            Mood::Happy => {
                let mut m = PathBuilder::new();
                m.move_to((ex - 13.0, ey + 6.0));
                m.quad_to((ex, ey - 14.0), (ex + 13.0, ey + 6.0));
                c.draw_path(&m.detach(), &stroke(p::INK, 9.0));
            }
            Mood::Dizzy => {
                for s in [-1.0f32, 1.0] { c.draw_line((ex - 11.0, ey - 11.0 * s), (ex + 11.0, ey + 11.0 * s), &stroke(p::INK, 8.0)); }
            }
            Mood::Wide | Mood::Sweat => {
                c.draw_circle((ex, ey), 19.0, &fill(p::WHITE));
                c.draw_circle((ex, ey), 19.0, &stroke(p::INK, 7.0));
                c.draw_circle((ex + 2.0 * (t * 21.0).sin(), ey + 2.0), if mood == Mood::Wide { 6.0 } else { 9.0 }, &fill(p::INK));
            }
            Mood::Calm => {
                c.draw_oval(Rect::from_xywh(ex - 9.0, ey - 13.0 * blink, 18.0, 26.0 * blink), &fill(p::INK));
                c.draw_circle((ex - 2.0, ey - 6.0 * blink), 3.5, &fill(p::WHITE));
            }
        }
    }
    for (cx, cy) in [(18.0f32, 114.0f32), (90.0, 130.0)] { c.draw_oval(Rect::from_xywh(cx - 13.0, cy - 6.0, 26.0, 13.0), &fill(alpha(p::CORAL, 0.45))); }
    let mouth = stroke(p::INK, 7.0);
    let mut m = PathBuilder::new();
    match mood {
        Mood::Happy | Mood::Calm => { m.move_to((38.0, 122.0)); m.quad_to((48.0, 135.0), (64.0, 128.0)); c.draw_path(&m.detach(), &mouth); }
        Mood::Wide => { c.draw_oval(Rect::from_xywh(43.0, 118.0, 18.0, 24.0), &fill(p::INK)); }
        Mood::Sweat | Mood::Dizzy => { m.move_to((34.0, 132.0)); m.quad_to((42.0, 118.0), (50.0, 130.0)); m.quad_to((58.0, 142.0), (66.0, 128.0)); c.draw_path(&m.detach(), &mouth); }
    }
    if mood == Mood::Sweat {
        let k = (t * 1.6).fract();
        let mut d = PathBuilder::new();
        let (x, y) = (112.0 + 34.0 * k, 40.0 + 60.0 * k * k);
        d.move_to((x, y - 24.0));
        d.quad_to((x + 20.0, y + 8.0), (x, y + 10.0));
        d.quad_to((x - 20.0, y + 8.0), (x, y - 24.0));
        inked(c, &d.detach(), p::MINT, 6.0);
    }
    c.restore();
}

/// Rings and short strokes where a button was hit.
pub fn smack_marks(c: &Canvas, at: Point, age: f32, size: f32) {
    if !(0.0..0.45).contains(&age) { return; }
    let k = ease::out_cubic(age / 0.45);
    for i in 0..10 {
        let a = i as f32 / 10.0 * std::f32::consts::TAU + 0.3;
        let (r0, r1) = (size * (0.5 + 0.9 * k), size * (0.8 + 1.2 * k));
        c.draw_line((at.x + a.cos() * r0, at.y + a.sin() * r0), (at.x + a.cos() * r1, at.y + a.sin() * r1), &stroke(alpha(p::CORAL, 1.0 - k), size * 0.13 * (1.0 - k) + 2.0));
    }
}

/// A pill with a label, centred on `at`, born with `pop` 0..1 and beyond (overshoot).
#[allow(clippy::too_many_arguments)]
pub fn pill(c: &Canvas, ctx: &Ctx, at: Point, size: f32, text: &str, color: Color, ink: Color, pop: f32, rot: f32) {
    if pop <= 0.02 { return; }
    let line = ctx.fonts.black(size, text);
    let (w, h) = (line.width + size * 1.3, size * 1.75);
    c.save();
    c.translate((at.x, at.y));
    c.scale((pop, pop));
    c.rotate(rot, None);
    card(c, Rect::from_xywh(-w / 2.0, -h / 2.0, w, h), h / 2.0, color, (size * 0.12).clamp(4.0, 8.0), size * 0.28);
    line.draw_mid(c, 0.0, size * 0.35, &fill(ink));
    c.restore();
}

/// How many replies the pile will hold, and where each one lands.
const PILE: usize = 560;
const COLS: usize = 26;

fn land_time(i: usize) -> f32 {
    let k = (i as f32 / PILE as f32).sqrt();
    b(cues::FIRST_REPLY) + k * (b(cues::WAVE) + 1.2 - b(cues::FIRST_REPLY))
}
/// Envelopes landed by time `t`; the unread badge counts them too.
pub fn landed(t: f32) -> usize { (0..PILE).take_while(|&i| land_time(i) <= t).count() }

/// The heap: every reply falls, flaps, lands on the ones below, bounces and topples into
/// place. `floor` is the table it stands on; `shove` shakes it after a slam at that time.
pub fn pile(c: &Canvas, t: f32, floor: f32, shove: f32) {
    let mut height = [0.0f32; COLS];
    for i in 0..PILE {
        let h = |k: f32| hash(i as f32 * 11.7 + k);
        let col = ((h(1.0) * COLS as f32) as usize + i) % COLS;
        let w = 128.0 + 56.0 * h(2.0);
        let x = -10.0 + col as f32 * (1940.0 / (COLS as f32 - 1.0)) + (h(3.0) - 0.5) * 50.0;
        let rest = floor - height[col] - w * 0.26;
        height[col] += 17.0 + 12.0 * h(4.0);
        let land = land_time(i);
        let fall = 0.42 + 0.2 * h(5.0);
        let u = t - (land - fall);
        if u < 0.0 { continue; }
        let age = t - land;
        let k = ease::in_quad(u / fall);
        let turn = (h(6.0) - 0.5) * 26.0;
        let spin = (h(7.0) - 0.5) * 380.0;
        let topple = 14.0 * (h(8.0) - 0.5) * 2.0 * spring::kick(age, 2.4, 6.0);
        let jump = -70.0 * spring::kick(t - shove - (x - 960.0).abs() * 0.00018, 1.7, 5.0).max(0.0) * (0.4 + h(9.0));
        c.save();
        c.translate((x + (1.0 - k) * (h(10.0) - 0.5) * 260.0 + (u * 7.0 + i as f32).sin() * 30.0 * (1.0 - k), lerp(-160.0, rest, k) + jump));
        c.rotate(turn + spin * (1.0 - k) + topple, None);
        let squash = if age >= 0.0 { 0.22 * spring::hit(age, 4.0, 11.0) } else { 0.0 };
        c.scale((1.0 + squash, 1.0 - squash));
        let color = match i % 9 { 2 => p::PEACH, 5 => p::MINT, 7 => p::LILAC_PALE, _ => p::PAPER };
        let flap = if age < 0.0 { (t * 17.0 + i as f32).sin().abs() } else if i % 7 == 3 { 0.8 } else { 0.0 };
        envelope(c, w, if age < 0.0 { 9.0 * (t * 13.0 + i as f32 * 2.0).sin() } else { 9.0 * spring::hit(age, 3.0, 8.0) }, flap, color);
        c.restore();
    }
}
