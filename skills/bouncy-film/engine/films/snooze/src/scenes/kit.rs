//! Parts this film's scenes share: the show header, the replay card, the speaker and the
//! blanket that wipes the lens. Bubbles and words come from the engine.
use super::art;
use crate::{cues, palette};
use film::engine::Ctx;
use film::glass;
use film::theme::{alpha, fill, stroke};
use film::{ease, spring};
use skia_safe::{Canvas, Color, PathBuilder, Point, RRect, Rect};

pub use film::words::*;

/// Phone apps cover the edges: keep what must be read inside x 64..1016, y 256..1540.
pub const LEFT: f32 = 64.0;
pub const WIDTH: f32 = 952.0;

/// The show's name tag. The dot beats; `jolt` seconds since something bumped it.
pub fn header(c: &Canvas, ctx: &Ctx, t: f32, jolt: f32) {
    let r = Rect::from_xywh(LEFT, 264.0, 560.0, 88.0);
    c.save();
    c.translate((0.0, -30.0 * spring::kick(jolt, 2.4, 5.0)));
    c.rotate(7.0 * spring::kick(jolt, 1.9, 4.0), Some(Point::new(r.left, r.center_y())));
    glass::pane(c, r, 44.0, alpha(palette::CREAM, 0.88), 1.0);
    let k = 1.0 + 0.35 * spring::hit(t % cues::B, 3.0, 9.0);
    c.draw_circle((r.left + 50.0, r.center_y()), 15.0 * k, &fill(palette::TANGERINE));
    ctx.fonts.black(44.0, "THE SNOOZE DESK").draw(c, r.left + 88.0, r.center_y() + 16.0, &fill(palette::INK));
    c.restore();
}

/// The card with the replay. `u` is seconds into the replay, `zoom` pushes in on `focus`.
pub const CARD: Rect = Rect { left: LEFT, top: 390.0, right: LEFT + WIDTH, bottom: 1010.0 };

#[allow(clippy::too_many_arguments)]
pub fn replay(c: &Canvas, ctx: &Ctx, t: f32, u: f32, minutes: f32, zoom: f32, focus: Point, over: impl FnOnce(&Canvas)) {
    let rr = RRect::new_rect_xy(CARD, 56.0, 56.0);
    let mut shade = fill(alpha(palette::INK, 0.30));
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
    c.draw_rrect(rr, &stroke(palette::INK, 10.0));
    // while the time runs away the big clock says it, so the badge steps aside
    let away = if minutes > 292.0 { 0.0 } else { ease::in_back(minutes / 20.0, 1.6) };
    if away >= 1.0 { return; }
    c.save();
    let tag = Rect::from_xywh(CARD.left + 28.0, CARD.top + 28.0, 288.0, 76.0);
    c.translate((tag.center_x(), tag.center_y()));
    c.scale((1.0 - away, 1.0 - away));
    c.translate((-tag.center_x(), -tag.center_y()));
    glass::pane(c, tag, 38.0, alpha(palette::INK, 0.62), 1.0);
    // the badge shows the time in the room, so a time skip reads
    let now = 7 * 60 + minutes.round() as i32;
    let label = format!("REPLAY {}:{:02}", now / 60, now % 60);
    ctx.fonts.black(38.0, &label).draw_mid(c, tag.center_x(), tag.center_y() + 14.0, &fill(palette::CREAM));
    c.restore();
}

/// Mo bottom left with his name tag. `land` is when he arrives; he talks while `talk` > 0.
#[allow(clippy::too_many_arguments)]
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
        c.draw_round_rect(r, 48.0, 48.0, &stroke(palette::INK, 6.0));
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
    c.draw_path(&p, &fill(palette::PINE));
    c.save();
    c.clip_path(&p, None, true);
    for i in 0..9 {
        let x = -100.0 + i as f32 * 160.0;
        let mut fold = PathBuilder::new();
        fold.move_to((x + wave(x, 1.0), top + 60.0));
        fold.cubic_to((x + 90.0, top + h * 0.3), (x - 70.0, top + h * 0.6), (x + 40.0 + wave(x, 3.0), top + h));
        c.draw_path(&fold.detach(), &stroke(alpha(palette::MINT, 0.28), 44.0));
    }
    c.restore();
    c.draw_path(&p, &stroke(palette::INK, 16.0));
}
